#!/usr/bin/env python3
"""Check the translated user docs (stdlib only; Python 3.8+).

    python3 -I scripts/check_docs_i18n.py links              # relative links and anchors, every language
    python3 -I scripts/check_docs_i18n.py labels             # UI labels quoted in de/pl/es docs exist in i18n/<lang>.tsv
    python3 -I scripts/check_docs_i18n.py compare DOC...     # DOC (e.g. FLASH_SAFETY): numbers, code, links, structure vs English

`compare` splits each file into items (a paragraph, a list item, a table row, a heading) and
requires the same item count, the same numbers (a decimal comma counts as a point), the same
`code` tokens and the same link targets (after mapping *_de.md etc. to the English file) per item.
"""
import os
import re
import sys

ROOT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
DOCS = os.path.join(ROOT, "docs")
LANGS = ("de", "pl", "es")
LINK_RE = re.compile(r"(?<!\!)\[[^\]]*\]\(([^)\s]+)\)")
FENCE_RE = re.compile(r"^(```|~~~)")


def read(path):
    with open(path, encoding="utf-8") as f:
        return f.read()


def md_files():
    out = []
    for base in (ROOT, DOCS):
        for n in sorted(os.listdir(base)):
            if n.endswith(".md"):
                out.append(os.path.join(base, n))
    return out


def slug(heading):
    """GitHub's anchor for a heading."""
    h = re.sub(r"`", "", heading.strip().lower())
    h = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", h)
    h = re.sub(r"[*_]", "", h)
    h = re.sub(r"[^\w\- ]", "", h, flags=re.UNICODE)
    return h.replace(" ", "-")


def anchors(path):
    out, seen, fence = set(), {}, False
    for line in read(path).splitlines():
        if FENCE_RE.match(line):
            fence = not fence
        m = None if fence else re.match(r"^#{1,6}\s+(.*)$", line)
        if m:
            s = slug(m.group(1))
            n = seen.get(s, 0)
            seen[s] = n + 1
            out.add(s if n == 0 else "%s-%d" % (s, n))
    return out


def check_links():
    bad = 0
    cache = {}
    for path in md_files():
        fence = False
        for no, line in enumerate(read(path).splitlines(), 1):
            if FENCE_RE.match(line):
                fence = not fence
            if fence:
                continue
            for m in LINK_RE.finditer(re.sub(r"`[^`]*`", "", line)):
                tgt = m.group(1)
                if re.match(r"^[a-z][a-z0-9+.-]*:", tgt):
                    continue
                f, _, a = tgt.partition("#")
                dest = path if f == "" else os.path.normpath(os.path.join(os.path.dirname(path), f))
                if not os.path.exists(dest):
                    print("%s:%d: missing file %s" % (os.path.relpath(path, ROOT), no, tgt))
                    bad += 1
                elif a and dest.endswith(".md"):
                    if dest not in cache:
                        cache[dest] = anchors(dest)
                    if a not in cache[dest]:
                        print("%s:%d: missing anchor %s" % (os.path.relpath(path, ROOT), no, tgt))
                        bad += 1
    print("links: %d problem(s)" % bad)
    return bad


def catalog(lang):
    d = {}
    for line in read(os.path.join(ROOT, "i18n", lang + ".tsv")).splitlines():
        if "\t" in line and not line.startswith("#"):
            k, v = line.split("\t", 1)
            d[k] = v.replace("\\n", "\n")
    return d


def norm_label(s):
    return re.sub(r"\s+", " ", s.strip().rstrip(":…").strip())


def label_ok(part, vals):
    allsegs = re.split(r"\s*(?::|·|,)\s+", part)
    segs = [x for x in allsegs if len(x) > 2 and not re.search(r"\d", x)]
    if len(allsegs) > 1 and segs:
        return all(label_ok(x, vals) or any(x.lower() in v.lower() for v in vals) for x in segs)
    p = norm_label(part)
    for v in vals:
        nv = norm_label(v)
        if p == nv or nv.startswith(p + " (") or nv.startswith(p + ":") or p in v:
            return True
    return False


# italic words that are not UI labels (titles of films, a lone key word, ...)
NOT_LABELS = {"Hackers", "Tron", "Feld", "Pole", "Campo", "campo"}
# quoted words that are not UI texts either (quoted terms of the guard's rule, a heading's name)
NOT_QUOTES = ("an Ort und Stelle", "zur selben Zeit", "essenzielle", "In VR nicht behauptet",
              "nicht mehr fragen",
              "w miejscu", "w tym samym czasie", "niezbędne", "Nie deklarowane w VR", "nie pytaj więcej",
              "en su sitio", "a la vez", "esenciales", "No se afirma en VR", "no preguntar más")
QUOTE_RE = re.compile(r"„([^“”]{3,}?)[“”]|“([^”]{3,}?)”|«([^»]{3,}?)»|\"([^\"]{3,}?)\"|”([^”]{3,}?)”")


def check_labels(extra_ignore):
    bad = 0
    for lang in LANGS:
        vals = list(catalog(lang).values())
        for path in sorted(os.listdir(DOCS)):
            if not path.endswith("_%s.md" % lang) and not path.endswith(".%s.md" % lang):
                continue
            if path.startswith("README-full") or path.startswith("INSTALL") or path.startswith("KEYS") or path.startswith("TROUBLE"):
                if "--all" not in sys.argv:
                    continue
            if path.startswith("VR-LINUX"):
                continue
            text = read(os.path.join(DOCS, path))
            text = re.sub(r"```.*?```", "", text, flags=re.S)
            text = re.sub(r"`[^`]*`", "", text)
            text = re.sub(r"\[[^\]]*\]\([^)]*\)", "", text)
            for m in re.finditer(r"(?<![*\w])\*([^*\n]+)\*(?![*\w])", text):
                for part in m.group(1).split(" › "):
                    if part in NOT_LABELS or part in extra_ignore or "0.2.0" in part:
                        continue
                    if not label_ok(part, vals):
                        print("%s: italic not in the %s catalog: *%s*" % (path, lang, part))
                        bad += 1
            for m in QUOTE_RE.finditer(text):
                q = re.sub(r"\s+", " ", next(g for g in m.groups() if g))
                if q in extra_ignore or q in NOT_QUOTES:
                    continue
                if not label_ok(q, vals) and not any(q.lower() in v.lower() for v in vals):
                    print("%s: quote not in the %s catalog: \"%s\"" % (path, lang, q))
                    bad += 1
    print("labels: %d problem(s)" % bad)
    return bad


def items(text):
    out, cur, fence = [], [], False

    def flush():
        if cur:
            out.append(" ".join(cur))
            cur.clear()

    for line in text.splitlines():
        if FENCE_RE.match(line):
            flush()
            fence = not fence
            out.append("FENCE")
            continue
        if fence:
            out.append("FENCE " + line)
            continue
        if not line.strip():
            flush()
        elif re.match(r"^(#|\||- |\d+\. )", line):
            flush()
            cur.append(line)
            if line.startswith(("#", "|")):
                flush()
        else:
            cur.append(line.strip())
    flush()
    return [i for i in out if not re.match(r"^\[English\]|^\*\*English\*\*", i)]


def facts(item, lang):
    links = [re.sub(r"_%s\.md" % lang, ".md", l.split("#")[0]).replace("README_%s" % lang, "README")
             for l in LINK_RE.findall(item)]
    s = re.sub(r"\]\([^)]*\)", "]", item)
    codes = sorted(re.findall(r"`([^`]*)`", s))
    s = re.sub(r"`[^`]*`", " ", s)
    s = re.sub(r"(?<=\d),(?=\d)", ".", s)
    s = re.sub(r"(?<=\d) (?=\d)", " ", s)
    nums = sorted(re.findall(r"\d+(?:\.\d+)?", s))
    return nums, codes, sorted(links)


# word quantities, counted per item: (name, English, de, pl, es)
WORDS = (
    ("twice", r"\btwice\b", r"zweimal", r"dwa razy|dwukrotnie", r"dos veces"),
    ("once", r"(?<!at )\bonce\b", r"(?<!auf )(?<!k)einmal", r"(?<!naraz )\braz\b|jednorazowo", r"(?<!a la )(?<!de )una vez"),
    ("half", r"\bhalf\b|\bhalves\b", r"\bhalb|Hälfte", r"połow|\bpół\b", r"\bmedi[oa]\b|\bmitad|\bmitades"),
    ("quarter", r"\bquarter\b", r"Viertel", r"ćwierć|jedną czwart|czwartą|czwart", r"cuarto"),
    ("third", r"\bthird\b|\bthirds\b", r"Drittel", r"trzec", r"tercio|tercera"),
    ("fifth", r"\bfifth\b", r"Fünftel", r"piąt", r"quinto|quinta"),
    ("tenth", r"\btenth", r"Zehntel", r"(?<!ść)(?<!sz)dziesiąt", r"décim"),
    ("twelfth", r"\btwelfth", r"Zwölftel", r"dwunast", r"duodécim|doceav"),
    ("sixtieth", r"\bsixtieth", r"sechzigstel", r"sześćdziesiąt", r"sesenta|sexagésim"),
    ("thirtieth", r"\bthirtieth", r"dreißigstel", r"trzydziest", r"treinta|trigésim"),
    ("twentieth", r"\btwentieth", r"zwanzigstel", r"dwudziest", r"veinte|vigésim"),
    ("atmost", r"\bat most\b|\bno more than\b", r"höchstens|nicht mehr als", r"najwyżej|co najwyżej|nie więcej niż", r"como máximo|a lo sumo|no más de|como mucho"),
    ("atleast", r"\bat least\b", r"mindestens", r"co najmniej|przynajmniej", r"al menos|como mínimo"),
)


def words(item, lang):
    if item.startswith("FENCE"):
        return {}
    idx = {"en": 1, "de": 2, "pl": 3, "es": 4}[lang]
    out = {}
    for w in WORDS:
        n = len(re.findall(w[idx], item, flags=re.I))
        if n:
            out[w[0]] = n
    return out


def compare(name):
    en = items(read(os.path.join(DOCS, name + ".md")))
    bad = 0
    for lang in LANGS:
        p = os.path.join(DOCS, "%s_%s.md" % (name, lang))
        if not os.path.exists(p):
            print("%s: missing" % p)
            bad += 1
            continue
        tr = items(read(p))
        if len(en) != len(tr):
            print("%s: %d items, English has %d" % (os.path.basename(p), len(tr), len(en)))
            bad += 1
        for i, (a, b) in enumerate(zip(en, tr)):
            fa, fb = facts(a, "xx"), facts(b, lang)
            wa, wb = words(a, "en"), words(b, lang)
            if wa != wb:
                print("%s item %d: quantity words differ\n   EN %s\n   %s %s\n   en: %s\n   tr: %s" % (
                    os.path.basename(p), i, wa, lang.upper(), wb, a[:110], b[:110]))
                bad += 1
            for what, x, y in zip(("numbers", "code", "links"), fa, fb):
                if x != y:
                    print("%s item %d: %s differ\n   EN %s\n   %s %s\n   en: %s\n   tr: %s" % (
                        os.path.basename(p), i, what, x, lang.upper(), y, a[:110], b[:110]))
                    bad += 1
                    break
        # list/table structure: the first characters of every item
        sa = [re.match(r"^(#+ |\||- |\d+\. |FENCE)?", x).group(0) for x in en]
        sb = [re.match(r"^(#+ |\||- |\d+\. |FENCE)?", x).group(0) for x in tr]
        if sa != sb:
            print("%s: list/table/heading structure differs" % os.path.basename(p))
            bad += 1
    print("compare %s: %d problem(s)" % (name, bad))
    return bad


if __name__ == "__main__":
    cmd = sys.argv[1] if len(sys.argv) > 1 else ""
    if cmd == "links":
        sys.exit(1 if check_links() else 0)
    if cmd == "labels":
        sys.exit(1 if check_labels(set()) else 0)
    if cmd == "compare":
        sys.exit(1 if sum(compare(n) for n in sys.argv[2:] if not n.startswith("--")) else 0)
    print(__doc__)
    sys.exit(2)
