#!/usr/bin/env python3
"""Contrôle en lecture seule les propositions de seuils des cas A1 à A12.

Les règles candidates sont recalculées puis comparées au relevé de l'oracle.
Le contrôle de cohérence est distinct de la qualification de la preuve.

Usage : apply_thresholds.py ORACLE.json [--dry-run] [--root RACINE]
"""
import argparse
import hashlib
import json
import math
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
FAMILY_BASES = {"exact-invariant": ["floating-point"], "error-level": ["oracle", "third-party"],
                "convergence-order": ["theory"]}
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
    if not math.isfinite(oracle):
        raise Refus(f"métrique {m['name']} : résultat non fini ({oracle})")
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
        draft = draft or (
            f"métrique {m['name']} : base {basis} incompatible avec {case['family']} "
            f"({', '.join(allowed)})"
        )
    elif case["family"] == "error-level":
        draft = draft or f"métrique {m['name']} : comparaison au code tiers à maillage égal requise"
    if o.get("sens") != kind:
        ecart = f"sens « {o.get('sens')} » dans le JSON, seuil {kind} selon le cas"
        raise Refus(f"métrique {m['name']} : {ecart}")
    ok = oracle <= value if kind == "max" else oracle >= value
    if not ok and draft is None:
        draft = f"{m['name']} : l'oracle ({oracle!r}) ne satisfait pas son propre seuil ({value!r})"
    return value, kind, basis, text, draft


def crosses(kind, v, value):
    return v > value if kind == "max" else v < value


def series_order(metric, records):
    """Minimum des pentes adjacentes sur les grilles déclarées dans le cas."""
    grids = metric["grids"]
    counts = [r["nx_longitudinal"] for r in records]
    if any(type(n) is not int or n <= 0 for series in (grids, counts) for n in series):
        raise Refus("les tailles de grille doivent être des entiers strictement positifs")
    if counts != grids or len(grids) < 3 or any(a >= b for a, b in zip(grids, grids[1:])):
        raise Refus(f"série de grilles {counts}, attendue {grids} strictement croissante")
    errors = [float(r[f"{metric['norm']}-{metric['quantity']}"]) for r in records]
    if any(not math.isfinite(e) or e <= 0.0 for e in errors):
        raise Refus(f"les erreurs doivent être positives et finies : {errors}")
    return min(
        (math.log(e1) - math.log(e2)) / math.log1p((n2 - n1) / n1)
        for e1, e2, n1, n2 in zip(errors, errors[1:], grids, grids[1:])
    )


def plan_case(case, oc):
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
        if m["kind"] == "order":
            calculated = series_order(m, oc.get("grilles", []))
            if not math.isclose(calculated, float(o["oracle"]), rel_tol=1e-12):
                raise Refus(f"ordre publié {o['oracle']!r}, minimum des pentes adjacentes {calculated!r}")
        value, kind, basis, text, draft = threshold(case, m, o)
        ref = float(o["seuil"])
        if not (value == ref or math.isclose(value, ref, rel_tol=1e-12, abs_tol=0.0)):
            raise Refus(f"métrique {m['name']} : seuil recalculé {value!r}, seuil du JSON {ref!r}")
        if draft:
            drafts.append(draft)
        rows.append((m["name"], float(o["oracle"]), value, kind, basis, text))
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


def main(argv=None):
    ap = argparse.ArgumentParser(
        description="Contrôle les propositions de seuils order1 de l'oracle, sans écriture.")
    ap.add_argument("oracle", type=Path, help="fichier JSON de l'oracle (oracle-seuils.json)")
    ap.add_argument("--dry-run", action="store_true", help="affiche le tableau, comme par défaut")
    ap.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[3])
    a = ap.parse_args(argv)
    raw = a.oracle.read_bytes()
    data, sha = json.loads(raw), hashlib.sha256(raw).hexdigest()
    checked, refused = 0, 0
    print(f"Oracle : {a.oracle.name} (sha256 {sha})")
    print(f"{'cas':30} {'métrique':26} {'oracle':>12} {'seuil':>10} sorte base")
    for cid in CI_CASES:
        path = a.root / "validation" / "cases" / cid / "case.toml"
        text = path.read_text(encoding="utf-8")
        case = tomllib.loads(text)
        try:
            if cid not in data.get("cas", {}):
                raise Refus("cas absent du JSON")
            rows, drafts, ft = plan_case(case, data["cas"][cid])
        except (Refus, KeyError, TypeError, ValueError) as r:
            refused += 1
            print(f"{cid:30} REFUSÉ : {r}")
            continue
        for name, o, v, k, b, rule in rows:
            print(f"{cid:30} {name:26} {o:12.4g} {v:10.3g} {k:5} {b} ({rule})")
        if ft is not None:
            print(f"{cid:30} instant proposé : {ft!r} s")
        for reason in drafts:
            print(f"{cid:30} reste draft : {reason}")
        checked += 1
    print(f"{checked} cas contrôlés, {refused} refusés. Aucun seuil écrit.")
    return int(bool(refused))


if __name__ == "__main__":
    sys.exit(main())
