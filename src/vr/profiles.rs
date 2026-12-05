//! The controllers the program suggests bindings for: Khronos's simple
//! controller (every runtime has it - the fallback), and the standard
//! bindings of Valve Index, Meta Touch (Quest 2, Rift S; Touch Plus and Pro
//! where the runtime knows them), Pico 4 / Neo 3, Windows Mixed Reality
//! and HP Reverb G2, and the HTC Vive wand. A profile from an extension is
//! suggested only when the runtime has the extension (a capability check,
//! [`Profile::ext`]); one the runtime refuses is left out, the rest stand.
//!
//! The actions: `aim` (the pointing pose, both hands), `select` (the
//! trigger: click a panel, choose a building), `stick` (turn on the right
//! hand, fly on the left), `teleport` (the right stick pushed ahead, or a
//! button where there is no stick), `menu` (show or hide the panels) and
//! `boost` (the grip: faster flight).

/// An action of the program's action set.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Act {
    Aim,
    Select,
    Stick,
    Teleport,
    Menu,
    Boost,
}

impl Act {
    pub const ALL: [Act; 6] = [
        Act::Aim,
        Act::Select,
        Act::Stick,
        Act::Teleport,
        Act::Menu,
        Act::Boost,
    ];

    /// The action's name (lower case, as OpenXR wants it).
    pub fn name(self) -> &'static str {
        match self {
            Act::Aim => "aim",
            Act::Select => "select",
            Act::Stick => "stick",
            Act::Teleport => "teleport",
            Act::Menu => "menu",
            Act::Boost => "boost",
        }
    }

    /// Its localized name (the runtime's binding editor shows it).
    pub fn label(self) -> &'static str {
        match self {
            Act::Aim => "Point",
            Act::Select => "Select",
            Act::Stick => "Turn and fly",
            Act::Teleport => "Teleport",
            Act::Menu => "Panels",
            Act::Boost => "Faster",
        }
    }
}

/// An OpenXR extension a profile needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ext {
    /// XR_EXT_hp_mixed_reality_controller.
    HpMixedReality,
    /// XR_BD_controller_interaction (Pico).
    BdController,
    /// XR_FB_touch_controller_pro.
    FbTouchPro,
    /// XR_META_touch_controller_plus.
    MetaTouchPlus,
    /// Not an extension: an OpenXR 1.1 instance (a profile 1.1 named; a 1.0
    /// runtime refuses its name - and the API's validation layer says so).
    OpenXr11,
}

/// A controller's profile and its bindings (action, path).
#[derive(Clone, Copy, Debug)]
pub struct Profile {
    pub path: &'static str,
    pub ext: Option<Ext>,
    pub bindings: &'static [(Act, &'static str)],
}

const L: &str = "/user/hand/left";
const R: &str = "/user/hand/right";
macro_rules! both {
    ($a:expr, $p:literal) => {
        [
            ($a, concat!("/user/hand/left", $p)),
            ($a, concat!("/user/hand/right", $p)),
        ]
    };
}

const SIMPLE: &[(Act, &str)] = &[
    both!(Act::Aim, "/input/aim/pose")[0],
    both!(Act::Aim, "/input/aim/pose")[1],
    both!(Act::Select, "/input/select/click")[0],
    both!(Act::Select, "/input/select/click")[1],
    // (no stick, two buttons a hand: the left's menu button shows the
    // panels, the right's teleports where that hand points; snap turns
    // from the panel's buttons)
    (Act::Menu, "/user/hand/left/input/menu/click"),
    (Act::Teleport, "/user/hand/right/input/menu/click"),
];

const INDEX: &[(Act, &str)] = &[
    both!(Act::Aim, "/input/aim/pose")[0],
    both!(Act::Aim, "/input/aim/pose")[1],
    both!(Act::Select, "/input/trigger/value")[0],
    both!(Act::Select, "/input/trigger/value")[1],
    both!(Act::Stick, "/input/thumbstick")[0],
    both!(Act::Stick, "/input/thumbstick")[1],
    (Act::Teleport, "/user/hand/right/input/a/click"),
    (Act::Menu, "/user/hand/left/input/b/click"),
    both!(Act::Boost, "/input/squeeze/value")[0],
    both!(Act::Boost, "/input/squeeze/value")[1],
];

const TOUCH: &[(Act, &str)] = &[
    both!(Act::Aim, "/input/aim/pose")[0],
    both!(Act::Aim, "/input/aim/pose")[1],
    both!(Act::Select, "/input/trigger/value")[0],
    both!(Act::Select, "/input/trigger/value")[1],
    both!(Act::Stick, "/input/thumbstick")[0],
    both!(Act::Stick, "/input/thumbstick")[1],
    (Act::Teleport, "/user/hand/right/input/a/click"),
    // (the left menu button: Meta's VRC.Quest.Input.1)
    (Act::Menu, "/user/hand/left/input/menu/click"),
    both!(Act::Boost, "/input/squeeze/value")[0],
    both!(Act::Boost, "/input/squeeze/value")[1],
];

const PICO: &[(Act, &str)] = &[
    both!(Act::Aim, "/input/aim/pose")[0],
    both!(Act::Aim, "/input/aim/pose")[1],
    both!(Act::Select, "/input/trigger/value")[0],
    both!(Act::Select, "/input/trigger/value")[1],
    both!(Act::Stick, "/input/thumbstick")[0],
    both!(Act::Stick, "/input/thumbstick")[1],
    (Act::Teleport, "/user/hand/right/input/a/click"),
    (Act::Menu, "/user/hand/left/input/menu/click"),
    both!(Act::Boost, "/input/squeeze/value")[0],
    both!(Act::Boost, "/input/squeeze/value")[1],
];

const WMR: &[(Act, &str)] = &[
    both!(Act::Aim, "/input/aim/pose")[0],
    both!(Act::Aim, "/input/aim/pose")[1],
    both!(Act::Select, "/input/trigger/value")[0],
    both!(Act::Select, "/input/trigger/value")[1],
    both!(Act::Stick, "/input/thumbstick")[0],
    both!(Act::Stick, "/input/thumbstick")[1],
    (Act::Teleport, "/user/hand/right/input/trackpad/click"),
    (Act::Menu, "/user/hand/left/input/menu/click"),
    both!(Act::Boost, "/input/squeeze/click")[0],
    both!(Act::Boost, "/input/squeeze/click")[1],
];

const HP: &[(Act, &str)] = &[
    both!(Act::Aim, "/input/aim/pose")[0],
    both!(Act::Aim, "/input/aim/pose")[1],
    both!(Act::Select, "/input/trigger/value")[0],
    both!(Act::Select, "/input/trigger/value")[1],
    both!(Act::Stick, "/input/thumbstick")[0],
    both!(Act::Stick, "/input/thumbstick")[1],
    (Act::Teleport, "/user/hand/right/input/a/click"),
    (Act::Menu, "/user/hand/left/input/menu/click"),
    both!(Act::Boost, "/input/squeeze/value")[0],
    both!(Act::Boost, "/input/squeeze/value")[1],
];

const VIVE: &[(Act, &str)] = &[
    both!(Act::Aim, "/input/aim/pose")[0],
    both!(Act::Aim, "/input/aim/pose")[1],
    both!(Act::Select, "/input/trigger/value")[0],
    both!(Act::Select, "/input/trigger/value")[1],
    // (the trackpad as the stick - pushed ahead and let go, a teleport;
    // aside, a snap turn. The teleport button is the right menu button,
    // not the pad's click: a click at the pad's edge turned and teleported
    // at once - review 12, L-6)
    both!(Act::Stick, "/input/trackpad")[0],
    both!(Act::Stick, "/input/trackpad")[1],
    (Act::Teleport, "/user/hand/right/input/menu/click"),
    (Act::Menu, "/user/hand/left/input/menu/click"),
    both!(Act::Boost, "/input/squeeze/click")[0],
    both!(Act::Boost, "/input/squeeze/click")[1],
];

/// Every profile suggested, the fallback first.
pub const PROFILES: &[Profile] = &[
    Profile {
        path: "/interaction_profiles/khr/simple_controller",
        ext: None,
        bindings: SIMPLE,
    },
    Profile {
        path: "/interaction_profiles/valve/index_controller",
        ext: None,
        bindings: INDEX,
    },
    Profile {
        path: "/interaction_profiles/oculus/touch_controller",
        ext: None,
        bindings: TOUCH,
    },
    // (Quest 3 / 3S: the runtimes differ in the name they report - OpenXR
    // 1.1's and the extension's; both, where known)
    Profile {
        path: "/interaction_profiles/meta/touch_plus_controller",
        ext: Some(Ext::OpenXr11),
        bindings: TOUCH,
    },
    Profile {
        path: "/interaction_profiles/meta/touch_controller_plus",
        ext: Some(Ext::MetaTouchPlus),
        bindings: TOUCH,
    },
    Profile {
        path: "/interaction_profiles/facebook/touch_controller_pro",
        ext: Some(Ext::FbTouchPro),
        bindings: TOUCH,
    },
    Profile {
        path: "/interaction_profiles/bytedance/pico4_controller",
        ext: Some(Ext::BdController),
        bindings: PICO,
    },
    Profile {
        path: "/interaction_profiles/bytedance/pico_neo3_controller",
        ext: Some(Ext::BdController),
        bindings: PICO,
    },
    Profile {
        path: "/interaction_profiles/microsoft/motion_controller",
        ext: None,
        bindings: WMR,
    },
    Profile {
        path: "/interaction_profiles/hp/mixed_reality_controller",
        ext: Some(Ext::HpMixedReality),
        bindings: HP,
    },
    Profile {
        path: "/interaction_profiles/htc/vive_controller",
        ext: None,
        bindings: VIVE,
    },
];

/// The hands' top-level paths.
pub const HANDS: [&str; 2] = [L, R];

#[cfg(test)]
mod tests {
    use super::*;

    /// Each profile binds pointing and selecting on both hands and a way
    /// to the panels; a profile with a stick binds it on both; every path
    /// is a hand's input of the form OpenXR takes, none twice.
    #[test]
    fn every_profile_points_selects_and_opens_the_panels() {
        for p in PROFILES {
            assert!(p.path.starts_with("/interaction_profiles/"), "{}", p.path);
            for hand in HANDS {
                for a in [Act::Aim, Act::Select] {
                    assert!(
                        p.bindings
                            .iter()
                            .any(|(b, path)| *b == a && path.starts_with(hand)),
                        "{} {a:?} {hand}",
                        p.path
                    );
                }
            }
            assert!(
                p.bindings.iter().any(|(b, _)| *b == Act::Menu),
                "{}",
                p.path
            );
            assert!(
                p.bindings.iter().any(|(b, _)| *b == Act::Teleport),
                "{}",
                p.path
            );
            // (no teleport on the stick's own click: a click at a pad's
            // edge turned and teleported at once - review 12, L-6)
            for (_, stick) in p.bindings.iter().filter(|(b, _)| *b == Act::Stick) {
                assert!(
                    !p.bindings
                        .iter()
                        .any(|(b, path)| *b == Act::Teleport && path.starts_with(stick)),
                    "{} {stick}",
                    p.path
                );
            }
            for (a, path) in p.bindings {
                assert!(
                    path.starts_with("/user/hand/left/input/")
                        || path.starts_with("/user/hand/right/input/"),
                    "{path}"
                );
                assert!(
                    path.bytes().all(|c| c.is_ascii_lowercase()
                        || c.is_ascii_digit()
                        || b"/_-.".contains(&c)),
                    "{path}"
                );
                if *a == Act::Aim {
                    assert!(path.ends_with("/aim/pose"));
                }
                let twice = p
                    .bindings
                    .iter()
                    .filter(|(b, q)| b == a && q == path)
                    .count();
                assert_eq!(twice, 1, "{} {path}", p.path);
            }
            let sticks = p.bindings.iter().filter(|(b, _)| *b == Act::Stick).count();
            assert!(sticks == 0 || sticks == 2, "{}", p.path);
        }
        // the fallback is Khronos's and needs nothing
        assert_eq!(
            PROFILES[0].path,
            "/interaction_profiles/khr/simple_controller"
        );
        assert!(PROFILES[0].ext.is_none());
        // Index, Touch, Pico, WMR among them
        for want in [
            "valve/index_controller",
            "oculus/touch_controller",
            "bytedance/pico4_controller",
            "microsoft/motion_controller",
        ] {
            assert!(PROFILES.iter().any(|p| p.path.ends_with(want)), "{want}");
        }
        let names: Vec<&str> = Act::ALL.iter().map(|a| a.name()).collect();
        for n in &names {
            assert!(n.bytes().all(|c| c.is_ascii_lowercase()));
        }
    }
}
