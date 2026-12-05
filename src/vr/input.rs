//! The controllers through OpenXR actions: one action set, the bindings of
//! [`super::profiles`] suggested profile by profile (a profile whose
//! extension the runtime lacks is not suggested; one it refuses is left
//! out and the rest stand), each hand's pointing pose located in the
//! stage every frame. Hand tracking comes later (P2).

use super::pose::{Pose, Quat};
use super::profiles::{Act, HANDS, PROFILES};
use super::session::{Enabled, Error};
use crate::math::vec3;
use openxr as xr;

/// One hand this frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct Hand {
    /// Where it points from, in the stage (None: not tracked).
    pub aim: Option<Pose>,
    /// The trigger (0..1), the stick (x right, y ahead), the grip.
    pub select: f32,
    pub stick: [f32; 2],
    pub boost: f32,
    /// The teleport and menu buttons.
    pub teleport: bool,
    pub menu: bool,
}

/// Both hands (0 left, 1 right).
#[derive(Clone, Copy, Debug, Default)]
pub struct Hands {
    pub hand: [Hand; 2],
}

pub struct Input {
    set: xr::ActionSet,
    aim: xr::Action<xr::Posef>,
    select: xr::Action<f32>,
    stick: xr::Action<xr::Vector2f>,
    teleport: xr::Action<bool>,
    menu: xr::Action<bool>,
    boost: xr::Action<f32>,
    paths: [xr::Path; 2],
    spaces: [xr::Space; 2],
    /// The profiles the runtime took.
    pub profiles: Vec<&'static str>,
}

impl Input {
    pub fn new(
        instance: &xr::Instance,
        session: &xr::Session<xr::Vulkan>,
        enabled: &Enabled,
    ) -> Result<Input, Error> {
        let e = |what: &'static str| move |r: xr::sys::Result| Error(format!("{what}: {r}"));
        let set = instance
            .create_action_set("afm", "Files matrix", 0)
            .map_err(e("the action set"))?;
        let paths = [
            instance.string_to_path(HANDS[0]).map_err(e("a hand"))?,
            instance.string_to_path(HANDS[1]).map_err(e("a hand"))?,
        ];
        let aim = set
            .create_action::<xr::Posef>(Act::Aim.name(), Act::Aim.label(), &paths)
            .map_err(e("an action"))?;
        let select = set
            .create_action::<f32>(Act::Select.name(), Act::Select.label(), &paths)
            .map_err(e("an action"))?;
        let stick = set
            .create_action::<xr::Vector2f>(Act::Stick.name(), Act::Stick.label(), &paths)
            .map_err(e("an action"))?;
        let teleport = set
            .create_action::<bool>(Act::Teleport.name(), Act::Teleport.label(), &paths)
            .map_err(e("an action"))?;
        let menu = set
            .create_action::<bool>(Act::Menu.name(), Act::Menu.label(), &paths)
            .map_err(e("an action"))?;
        let boost = set
            .create_action::<f32>(Act::Boost.name(), Act::Boost.label(), &paths)
            .map_err(e("an action"))?;
        let mut profiles = Vec::new();
        for p in PROFILES {
            if p.ext.is_some_and(|x| !enabled.has(x)) {
                continue;
            }
            let Ok(profile) = instance.string_to_path(p.path) else {
                continue;
            };
            let mut bindings = Vec::new();
            for (act, path) in p.bindings {
                let Ok(path) = instance.string_to_path(path) else {
                    continue;
                };
                bindings.push(match act {
                    Act::Aim => xr::Binding::new(&aim, path),
                    Act::Select => xr::Binding::new(&select, path),
                    Act::Stick => xr::Binding::new(&stick, path),
                    Act::Teleport => xr::Binding::new(&teleport, path),
                    Act::Menu => xr::Binding::new(&menu, path),
                    Act::Boost => xr::Binding::new(&boost, path),
                });
            }
            // (a profile the runtime does not know - OpenXR 1.1's name on a
            // 1.0 runtime - is refused: the others stand)
            if instance
                .suggest_interaction_profile_bindings(profile, &bindings)
                .is_ok()
            {
                profiles.push(p.path);
            }
        }
        if profiles.is_empty() {
            return Err(Error("the runtime took no controller's bindings".into()));
        }
        session
            .attach_action_sets(&[&set])
            .map_err(e("the actions"))?;
        let spaces = [
            aim.create_space(session, paths[0], xr::Posef::IDENTITY)
                .map_err(e("a hand's space"))?,
            aim.create_space(session, paths[1], xr::Posef::IDENTITY)
                .map_err(e("a hand's space"))?,
        ];
        Ok(Input {
            set,
            aim,
            select,
            stick,
            teleport,
            menu,
            boost,
            paths,
            spaces,
            profiles,
        })
    }

    /// The hands at `time`, located in `stage` (the floor's place lifted by
    /// `floor_offset`). Without the focus (the runtime's menu over the
    /// program): nothing pressed.
    pub fn read(
        &self,
        session: &xr::Session<xr::Vulkan>,
        stage: &xr::Space,
        time: xr::Time,
        floor_offset: f32,
        focused: bool,
    ) -> Hands {
        let mut out = Hands::default();
        if !focused || session.sync_actions(&[(&self.set).into()]).is_err() {
            return out;
        }
        for k in 0..2 {
            let p = self.paths[k];
            let h = &mut out.hand[k];
            h.select = self
                .select
                .state(session, p)
                .map(|s| if s.is_active { s.current_state } else { 0.0 })
                .unwrap_or(0.0);
            h.stick = self
                .stick
                .state(session, p)
                .map(|s| {
                    if s.is_active {
                        [s.current_state.x, s.current_state.y]
                    } else {
                        [0.0; 2]
                    }
                })
                .unwrap_or([0.0; 2]);
            h.boost = self
                .boost
                .state(session, p)
                .map(|s| if s.is_active { s.current_state } else { 0.0 })
                .unwrap_or(0.0);
            h.teleport = self
                .teleport
                .state(session, p)
                .is_ok_and(|s| s.is_active && s.current_state);
            h.menu = self
                .menu
                .state(session, p)
                .is_ok_and(|s| s.is_active && s.current_state);
            let active = self.aim.is_active(session, p).unwrap_or(false);
            if active && let Ok(loc) = self.spaces[k].locate(stage, time) {
                let f = loc.location_flags;
                if f.contains(xr::SpaceLocationFlags::POSITION_VALID)
                    && f.contains(xr::SpaceLocationFlags::ORIENTATION_VALID)
                {
                    let mut pose = from_xr(loc.pose);
                    pose.position.y += floor_offset;
                    h.aim = Some(pose);
                }
            }
        }
        out
    }
}

/// An OpenXR pose as ours.
pub fn from_xr(p: xr::Posef) -> Pose {
    Pose {
        orientation: Quat {
            x: p.orientation.x,
            y: p.orientation.y,
            z: p.orientation.z,
            w: p.orientation.w,
        }
        .normalized(),
        position: vec3(p.position.x, p.position.y, p.position.z),
    }
}

/// A pose back to OpenXR's.
pub fn to_xr(p: Pose) -> xr::Posef {
    xr::Posef {
        orientation: xr::Quaternionf {
            x: p.orientation.x,
            y: p.orientation.y,
            z: p.orientation.z,
            w: p.orientation.w,
        },
        position: xr::Vector3f {
            x: p.position.x,
            y: p.position.y,
            z: p.position.z,
        },
    }
}
