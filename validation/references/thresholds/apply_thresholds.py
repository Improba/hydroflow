#!/usr/bin/env python3
"""Pose par programme les seuils order1 des quatorze contrôles de la CI.

Règles : spécification du corpus R-B2, section 4. Le seuil est recalculé ici, sans lire
celui de l'oracle, puis comparé à la valeur `seuil` du fichier JSON du contradicteur :
deux calculs indépendants doivent s'accorder. Python standard seulement.

Usage : apply_thresholds.py ORACLE.json [--dry-run] [--ready] [--root RACINE]
"""
import argparse
import hashlib
import json
import math
import re
import sys
import tomllib
from decimal import ROUND_CEILING, Decimal
from pathlib import Path

CI_CASES = [
    "a01-lac-au-repos-immerge", "a02-lac-au-repos-ile", "a03-conservation-volume", "a04-symetries",
    "a05-rupture-fond-mouille", "a06-rupture-fond-sec", "a07-bosse-fluviale", "a07-bosse-transcritique",
    "a07-bosse-ressaut", "a08-canal-frottement-ressaut", "a09-ecoulement-uniforme", "a10-mise-au-repos",
    "a11-thacker-plan", "a12-onde-simple",
]
EPS = 2.2e-16
ZERO_METRICS = {"min-depth", "sign-changes", "non-finite-count", "hash-mismatch-count"}
EXACT_IN_ERROR_LEVEL = {"transposition", "volume-drift"}
SMOOTH_MODULES = {"simple_wave"}
COVERS = ["format", "reference", "thresholds", "parameters"]
FAMILY_BASES = {"exact-invariant": ["floating-point"], "error-level": ["oracle", "third-party"],
                "convergence-order": ["theory", "oracle", "third-party"]}
JSON_RULE = {"flottant": "flottant", "erreur": "erreur", "ressaut": "ressaut", "positivite": "zero",
             "compte-exact": "zero", "ordre-lisse": "ordre-lisse", "ordre-discontinu": "ordre-discontinu"}
RULE_TEXT = {
    "flottant": "invariant exact, 10 x {n} pas x 2,2e-16 x échelle {scale!r}, puissance de dix supérieure",
    "zero": "seuil 0 exact (hauteur négative ou compte entier)",
    "erreur": "niveau d'erreur, 1,5 x oracle arrondi au-dessus à deux chiffres significatifs",
    "ressaut": "position de ressaut, une maille ({cell!r} m)",
    "ordre-lisse": "ordre sur solution lisse, ordre théorique 1 moins 0,2",
    "ordre-discontinu": "ordre sur solution discontinue, ordre de l'oracle moins 0,15",
}


class Refus(Exception):
    """Le cas ne peut pas recevoir de seuil ; le message dit pourquoi."""


def pow10_above(x):
    if not x > 0:
        raise Refus(f"échelle flottante nulle ou négative ({x!r})")
    e = math.ceil(math.log10(x))
    if 10.0 ** (e - 1) >= x:
        e -= 1
    return float(f"1e{e}")


def two_digits_above(x):
    d = Decimal(repr(x)) * Decimal("1.5")
    if d == 0:
        return 0.0
    return float(d.quantize(Decimal(1).scaleb(d.adjusted() - 1), rounding=ROUND_CEILING))


def bed_a01(x, y):
    return 0.5 * math.sin(2 * math.pi * x / 64) * math.cos(2 * math.pi * y / 32) + (0.3 if x > 40 else 0.0)


def bed_a02(x, y):
    if 44 <= x < 50 and 10 <= y < 16:
        return 2.5
    return bed_a01(x, y) + max(0.0, 3 * (1 - math.hypot(x - 20, y - 40) / 12))


def height_scale(cid, s):
    """H : plus grande cote de surface initiale, comptée depuis le point le plus bas du fond."""
    if cid[:3] in ("a01", "a02", "a03"):
        bed = bed_a01 if cid.startswith("a01") else bed_a02
        dx = s["cell_size_m"]
        centres = ((i, j) for i in range(s["cells_x"]) for j in range(s["cells_y"]))
        zmin = min(bed((i + 0.5) * dx, (j + 0.5) * dx) for i, j in centres)
        return s["initial_surface_m"] - zmin
    if cid.startswith("a04"):
        return max(s["disk_depth_m"], s["outer_depth_m"])
    if "depth_left_m" in s:
        return max(s["depth_left_m"], s["depth_right_m"])
    raise Refus("échelle de hauteur non définie pour ce cas dans l'outil")


def scale_for(cid, s, unit):
    if unit == "1":
        return 1.0
    h = height_scale(cid, s)
    if unit == "m":
        return h
    if unit == "m2/s":
        return h * math.sqrt(s.get("gravity_m_s2", 9.81) * h)
    raise Refus(f"unité {unit} sans échelle flottante définie")


def rule_for(case, m):
    if m["name"] in ZERO_METRICS:
        return "zero"
    if m["kind"] == "order":
        lisse = case["setup"].get("reference_module") in SMOOTH_MODULES
        return "ordre-lisse" if lisse else "ordre-discontinu"
    if m["name"] == "jump-position":
        return "ressaut"
    if case["family"] == "exact-invariant" or m["name"] in EXACT_IN_ERROR_LEVEL:
        return "flottant"
    return "erreur"


def threshold(case, m, o):
    """Rend (valeur, sorte, base, règle en clair, raison de rester draft ou None)."""
    cid, s, rule = case["id"], case["setup"], rule_for(case, m)
    if JSON_RULE.get(o.get("regle")) != rule:
        ecart = f"règle « {o.get('regle')} » dans le JSON, « {rule} » selon le cas"
        raise Refus(f"métrique {m['name']} : {ecart}")
    oracle, draft = float(o["oracle"]), None
    if rule == "flottant":
        n = s.get("steps", o.get("pas"))
        scale = scale_for(cid, s, m["unit"])
        value, kind, basis = pow10_above(10 * n * EPS * scale), "max", "floating-point"
        text = RULE_TEXT[rule].format(n=n, scale=scale)
    elif rule == "zero":
        value, kind, basis, text = 0.0, "max", "floating-point", RULE_TEXT[rule]
    elif rule == "erreur":
        value, kind, basis, text = two_digits_above(oracle), "max", "oracle", RULE_TEXT[rule]
    elif rule == "ressaut":
        cell = s["cell_size_m"]
        value, kind, basis, text = cell, "max", "oracle", RULE_TEXT[rule].format(cell=cell)
        if oracle > 2 * cell / 3:
            draft = f"{m['name']} : écart de l'oracle {oracle!r} m au-delà des deux tiers de maille"
    elif rule == "ordre-lisse":
        value, kind, basis, text = 0.8, "min", "theory", RULE_TEXT[rule]
    else:
        value, kind, basis, text = oracle - 0.15, "min", "oracle", RULE_TEXT[rule]
    allowed = FAMILY_BASES.get(case["family"], [])
    if basis not in allowed:
        text += f" ; base {allowed[0]} imposée par la famille {case['family']} à la place de {basis}"
        basis = allowed[0]
    if o.get("sens") != kind:
        ecart = f"sens « {o.get('sens')} » dans le JSON, seuil {kind} selon le cas"
        raise Refus(f"métrique {m['name']} : {ecart}")
    ok = oracle <= value if kind == "max" else oracle >= value
    if not ok and draft is None:
        draft = f"{m['name']} : l'oracle ({oracle!r}) ne satisfait pas son propre seuil ({value!r})"
    return value, kind, basis, text, draft


def crosses(kind, v, value):
    return v > value if kind == "max" else v < value


def plan_case(case, oc, json_name, json_sha):
    """Calcule le plan d'un cas ; lève Refus si les deux calculs ne s'accordent pas."""
    cid = case["id"]
    names = [m["name"] for m in case["metric"]]
    jm = oc.get("metriques", {})
    for n in names:
        if n not in jm:
            raise Refus(f"métrique {n} du case.toml absente du JSON")
    for n in jm:
        if n not in names:
            raise Refus(f"métrique {n} du JSON absente du case.toml")
    rows, drafts, done = [], [], {}
    for m in case["metric"]:
        if any(t["config"] == "order1" for t in m.get("threshold", [])):
            raise Refus(f"métrique {m['name']} : un seuil order1 existe déjà")
        o = jm[m["name"]]
        value, kind, basis, text, draft = threshold(case, m, o)
        ref = float(o["seuil"])
        if not (value == ref or math.isclose(value, ref, rel_tol=1e-12, abs_tol=0.0)):
            raise Refus(f"métrique {m['name']} : seuil recalculé {value!r}, seuil du JSON {ref!r}")
        if draft:
            drafts.append(draft)
        just = f"Oracle {float(o['oracle'])!r} ; règle : {text} ; source {json_name} (sha256 {json_sha})."
        rows.append((m["name"], float(o["oracle"]), value, kind, basis, just))
        done[m["name"]] = (kind, value)
    final_time = None
    if "final_time_rule" in case["setup"] and "final_time_s" not in case["setup"]:
        st = oc.get("stationnarite") or {}
        t = st.get("retenue_s")
        if t is None or not st.get("critere_atteint", False):
            raise Refus("instant stationnaire absent du JSON ou critère non atteint")
        if t % 100 != 0 or t < st.get("premier_instant_s", 0):
            raise Refus(f"instant stationnaire {t} non arrondi à la centaine supérieure")
        final_time = float(t)
    if case["family"] == "error-level":
        degr = oc.get("degradations")
        if not degr:
            drafts.append("garde-fou non vérifiable : pas de section degradations dans le JSON")
        else:
            hits = [f"{d}/{n}" for d, info in degr.items() if not d.startswith("cfl")
                    for n, v in info.get("metriques", {}).items()
                    if n in done and crosses(done[n][0], float(v["oracle"]), done[n][1])]
            if not hits:
                drafts.append("seuils non discriminants : aucune dégradation ne franchit un seuil")
    return rows, drafts, final_time


def insert_text(text, rows, final_time):
    lines = text.split("\n")
    out, i, current = [], 0, None
    by_name = {r[0]: r for r in rows}

    def block(r):
        return ["", "[[metric.threshold]]", 'config = "order1"', f'kind = "{r[3]}"', f"value = {r[2]!r}",
                f'basis = "{r[4]}"', "justification = " + json.dumps(r[5], ensure_ascii=False)]

    while i < len(lines):
        line = lines[i]
        if line.startswith("[") and current is not None:
            while out and out[-1] == "":
                out.pop()
            out += block(by_name.pop(current)) + [""]
            current = None
        if line == "[[metric]]":
            mname = re.match(r'name = "(.+)"$', lines[i + 1]).group(1)
            current = mname if mname in by_name else None
        if final_time is not None and line.startswith("final_time_rule = "):
            out += [line, f"final_time_s = {final_time!r}"]
            i += 1
            continue
        out.append(line)
        i += 1
    if by_name:
        raise Refus(f"insertion impossible pour {', '.join(by_name)}")
    return "\n".join(out)


def set_covers(text):
    m = re.search(r"^covers = (\[.*\])$", text, re.M)
    have = set(json.loads(m.group(1))) | {"thresholds"}
    new = [c for c in COVERS if c in have]
    missing = [c for c in COVERS if c not in have]
    return text[:m.start(1)] + json.dumps(new) + text[m.end(1):], missing


def main(argv=None):
    ap = argparse.ArgumentParser(
        description="Pose les seuils order1 des contrôles de la CI à partir de l'oracle.")
    ap.add_argument("oracle", type=Path, help="fichier JSON de l'oracle (oracle-seuils.json)")
    ap.add_argument("--dry-run", action="store_true", help="affiche le tableau sans rien écrire")
    ap.add_argument("--ready", action="store_true", help="passe à ready les cas complets")
    ap.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[3])
    a = ap.parse_args(argv)
    raw = a.oracle.read_bytes()
    data, sha = json.loads(raw), hashlib.sha256(raw).hexdigest()
    plans, refused = {}, []
    print(f"Oracle : {a.oracle.name} (sha256 {sha})")
    print(f"{'cas':30} {'métrique':26} {'oracle':>12} {'seuil':>10} sorte base")
    for cid in CI_CASES:
        path = a.root / "validation" / "cases" / cid / "case.toml"
        text = path.read_text(encoding="utf-8")
        case = tomllib.loads(text)
        try:
            if cid not in data.get("cas", {}):
                raise Refus("cas absent du JSON")
            rows, drafts, ft = plan_case(case, data["cas"][cid], a.oracle.name, sha)
        except Refus as r:
            refused.append(cid)
            print(f"{cid:30} REFUSÉ : {r}")
            continue
        for name, o, v, k, b, just in rows:
            mark = " (imposée par la famille)" if "imposée par la famille" in just else ""
            print(f"{cid:30} {name:26} {o:12.4g} {v:10.3g} {k:5} {b}{mark}")
        if ft is not None:
            print(f"{cid:30} final_time_s = {ft!r}")
        for d in drafts:
            print(f"{cid:30} reste draft : {d}")
        plans[cid] = (path, text, rows, drafts, ft)
    print(f"{len(plans)} cas acceptés, {len(refused)} refusés")
    if refused:
        print("Rien n'est écrit tant qu'un cas est refusé.")
        return 1
    if a.dry_run:
        return 0
    for cid, (path, text, rows, drafts, ft) in plans.items():
        new = insert_text(text, rows, ft)
        complete = False
        if a.ready:
            new, missing = set_covers(new)
            complete = not drafts and not missing
        if complete:
            new = new.replace('status = "draft"', 'status = "ready"', 1)
        elif a.ready:
            why = drafts + ([f"covers sans {', '.join(missing)} (relecture)"] if missing else [])
            print(f"{cid} reste draft : {' ; '.join(why)}")
        tmp = path.with_suffix(".toml.tmp")
        tmp.write_text(new, encoding="utf-8")
        tmp.replace(path)
        print(f"{cid} : seuils écrits{' et état ready' if complete else ''}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
