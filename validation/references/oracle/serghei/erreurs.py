#!/usr/bin/env python3
"""Calcul des erreurs et verdicts de la qualification de SERGHEI-SWE.
Lit sorties/<run>/output.nc, ecrit sorties/qualification.json. Aucun chiffre recopie a la main :
seules les valeurs publiees et les tolerances ci-dessous sont des constantes, recopiees de
TOLERANCES-AVANT-EXECUTION.md (non modifie)."""

import json, os, sys
import numpy as np
import netCDF4

HERE = os.path.dirname(os.path.abspath(__file__))
PREFIX = os.environ.get("SERGHEI_PREFIX", "")  # "" pour la v2.1.0, "v1.0" pour le repli
G = 9.81
# ---- constantes recopiees du fichier de tolerances ----
TOL_N1_LINF_SURFACE = 1e-12  # m, mailles mouillees
TOL_N1_LINF_DEBIT = 1e-12  # m2/s
PUB_R1000_L1 = 0.00396  # m, table 3, n = 1000
TOL_R1000_REL = 0.15
PUB_R10000_L1 = 0.00068  # m, table 3, n = 10000
PUB_RATE = 0.76
TOL_RATE = 0.10
PUB_STOKER_L1 = 0.00265  # m, table A2 (informatif, sans tolerance)
# --------------------------------------------------------


def lire(run):
    d = netCDF4.Dataset(os.path.join(HERE, PREFIX, run, "output.nc"))
    out = {k: np.array(d[k][:]) for k in ("t", "x", "h", "h+z", "u", "z")}
    d.close()
    return out


def ritter(x, t, hL, x0):
    c = np.sqrt(G * hL)
    h = np.where(
        x <= x0 - t * c,
        hL,
        np.where(x >= x0 + 2 * t * c, 0.0, 4.0 / (9 * G) * (c - (x - x0) / (2 * t)) ** 2),
    )
    return h


def stoker(x, t, hL, hR, x0):
    cL = np.sqrt(G * hL)
    f = lambda cm: -8 * G * hR * cm**2 * (cL - cm) ** 2 + (cm**2 - G * hR) ** 2 * (cm**2 + G * hR)
    lo, hi = np.sqrt(G * hR), cL
    for _ in range(200):
        mid = 0.5 * (lo + hi)
        if f(lo) * f(mid) <= 0:
            hi = mid
        else:
            lo = mid
    cm = 0.5 * (lo + hi)
    hm = cm**2 / G
    um = 2 * (cL - cm)
    s = hm * um / (hm - hR)
    xi = (x - x0) / t
    fan = 4.0 / (9 * G) * (cL - xi / 2) ** 2
    return np.where(xi <= -cL, hL, np.where(xi <= um - cm, fan, np.where(xi <= s, hm, hR))), dict(
        cm=cm, hm=hm, um=um, s=s
    )


def normes(e, dx):
    a = np.abs(e)
    return dict(
        n=int(e.size),
        L1_nonpondere=float(a.sum()),
        L2_nonpondere=float(np.sqrt((e**2).sum())),
        Linf=float(a.max()),
        L1_pondere_dx=float(a.sum() * dx),
        L2_pondere_dx=float(np.sqrt((e**2).sum() * dx)),
        L1_normalise_n=float(a.sum() / e.size),
    )


def profil(run):
    r = lire(run)
    h = r["h"][-1]
    spread = float(np.abs(h - h[0]).max())  # dispersion entre les lignes transversales
    return r, h.mean(axis=0), spread


def dam(run, hL, hR, x0=5.0, T=6.0):
    r, h, spread = profil(run)
    x = r["x"]
    n = x.size
    dx = 10.0 / n
    t = float(r["t"][-1])
    if hR == 0:
        ex = ritter(x, T, hL, x0)
    else:
        ex, _ = stoker(x, T, hL, hR, x0)
    res = normes(h - ex, dx)
    res.update(
        t_final=t,
        dx=dx,
        dispersion_transversale=spread,
        x_premier_centre=float(x[0]),
        masse_initiale=float(hL * x0 + hR * (10 - x0)),
        masse_finale=float(h.sum() * dx),
    )
    return res, h, ex


def taux(c, f):
    return dict(
        pondere_dx=float(np.log10(c["L1_pondere_dx"] / f["L1_pondere_dx"])),
        normalise_n=float(np.log10(c["L1_normalise_n"] / f["L1_normalise_n"])),
        somme_non_ponderee_article=float(np.log10(c["L1_nonpondere"] / f["L1_nonpondere"])),
    )


Q = {
    "constantes": dict(
        TOL_N1_LINF_SURFACE=TOL_N1_LINF_SURFACE,
        TOL_N1_LINF_DEBIT=TOL_N1_LINF_DEBIT,
        PUB_R1000_L1=PUB_R1000_L1,
        TOL_R1000_REL=TOL_R1000_REL,
        PUB_R10000_L1=PUB_R10000_L1,
        PUB_RATE=PUB_RATE,
        TOL_RATE=TOL_RATE,
        PUB_STOKER_L1=PUB_STOKER_L1,
        g=G,
    )
}

# ---------------- Niveau 1 ----------------
r = lire("n1")
h0, h1, e0, e1, u1 = r["h"][0], r["h"][-1], r["h+z"][0], r["h+z"][-1], r["u"][-1]
mouille = (h0 > 0) & (h1 > 0)
lin_surf = float(np.abs(e1 - e0)[mouille].max())
q = h1 * u1
lin_q = float(np.abs(q).max())
ref = np.loadtxt(
    os.path.join(HERE, "..", "cas", "n1_lac_repos", "ReferenceData", "swashes-output.dat"), comments="#"
)
surf_ref = ref[:, 5]
lin_ref = float(np.abs(e1[1] - surf_ref)[mouille[1]].max())
Q["niveau1"] = dict(
    t_final=float(r["t"][-1]),
    n_mailles_mouillees_par_ligne=int(mouille[1].sum()),
    Linf_surface_vs_etat_initial=lin_surf,
    Linf_debit=lin_q,
    Linf_surface_vs_SWASHES_ReferenceData=lin_ref,
    verdict_surface=bool(lin_surf <= TOL_N1_LINF_SURFACE),
    verdict_debit=bool(lin_q <= TOL_N1_LINF_DEBIT),
)
Q["niveau1"]["verdict"] = Q["niveau1"]["verdict_surface"] and Q["niveau1"]["verdict_debit"]
# temoin negatif niveau 1 : champ decale de 1 mm
lin_t = float(np.abs((e1 + 1e-3) - e0)[mouille].max())
Q["temoin_negatif_niveau1"] = dict(
    decalage_m=1e-3,
    Linf_surface=lin_t,
    passe_la_tolerance=bool(lin_t <= TOL_N1_LINF_SURFACE),
    attendu="echec",
    verdict_temoin=bool(lin_t > TOL_N1_LINF_SURFACE),
)

# ---------------- Niveau 2 : Ritter ----------------
c1, h_c, ex_c = dam("r1000", 0.005, 0.0)
c2, h_f, ex_f = dam("r10000", 0.005, 0.0)
rel = abs(c1["L1_nonpondere"] - PUB_R1000_L1) / PUB_R1000_L1
rel10 = abs(c2["L1_nonpondere"] - PUB_R10000_L1) / PUB_R10000_L1
tx = taux(c1, c2)
tx_pub = float(np.log10(PUB_R1000_L1 / PUB_R10000_L1))
Q["niveau2"] = dict(
    n1000=c1,
    n10000=c2,
    ecart_relatif_L1_1000=float(rel),
    ecart_relatif_L1_10000_informatif=float(rel10),
    taux_observe=tx,
    taux_publie_recalcule_a_partir_des_deux_L1_publies=tx_pub,
    verdict_2a=bool(rel <= TOL_R1000_REL),
    verdict_2b_convention_article=bool(abs(tx["somme_non_ponderee_article"] - PUB_RATE) <= TOL_RATE),
    verdict_2b_pondere=bool(abs(tx["pondere_dx"] - PUB_RATE) <= TOL_RATE),
)
Q["niveau2"]["verdict_2b"] = Q["niveau2"]["verdict_2b_convention_article"]
Q["niveau2"]["verdict"] = Q["niveau2"]["verdict_2a"] and Q["niveau2"]["verdict_2b"]
# temoin negatif niveau 2 : exacte avec barrage deplace de 0,5 m, meme chaine
x1 = lire("r1000")["x"]
x2 = lire("r10000")["x"]
w1 = normes(ritter(x1, 6.0, 0.005, 5.5) - ex_c, 10.0 / x1.size)
w2 = normes(ritter(x2, 6.0, 0.005, 5.5) - ex_f, 10.0 / x2.size)
wr = abs(w1["L1_nonpondere"] - PUB_R1000_L1) / PUB_R1000_L1
wt = taux(w1, w2)
Q["temoin_negatif_niveau2"] = dict(
    deplacement_barrage_m=0.5,
    n1000=w1,
    n10000=w2,
    ecart_relatif_L1_1000=float(wr),
    taux=wt,
    passe_2a=bool(wr <= TOL_R1000_REL),
    passe_2b=bool(abs(wt["somme_non_ponderee_article"] - PUB_RATE) <= TOL_RATE),
    attendu="echec",
    verdict_temoin=bool(wr > TOL_R1000_REL),
)
# variante : sortie du code comparee a l'exacte deplacee
v1 = normes(h_c - ritter(x1, 6.0, 0.005, 5.5), 10.0 / x1.size)
Q["temoin_negatif_niveau2"]["sortie_du_code_contre_exacte_deplacee_n1000"] = dict(
    L1_nonpondere=v1["L1_nonpondere"],
    ecart_relatif=float(abs(v1["L1_nonpondere"] - PUB_R1000_L1) / PUB_R1000_L1),
    verdict_temoin=bool(abs(v1["L1_nonpondere"] - PUB_R1000_L1) / PUB_R1000_L1 > TOL_R1000_REL),
)

# ---------------- Sensibilites (informatives) ----------------
sens = {}
for name, (hL, hR) in {
    k: v
    for k, v in [
        ("r1000_dry1e-3", (0.005, 0.0)),
        ("r1000_cfl0.25", (0.005, 0.0)),
        ("r1000_cfl0.45", (0.005, 0.0)),
        ("r1000_dry1e-9", (0.005, 0.0)),
        ("r1000_transmissive", (0.005, 0.0)),
    ]
}.items():
    if os.path.exists(os.path.join(HERE, PREFIX, name, "output.nc")):
        sens[name] = dam(name, hL, hR)[0]
for nm in ("r10000_cfl0.25", "r10000_cfl0.45", "r10000_dry1e-9", "r10000_dry1e-3"):
    if os.path.exists(os.path.join(HERE, PREFIX, nm, "output.nc")):
        sens[nm] = dam(nm, 0.005, 0.0)[0]
Q["sensibilites_informatives"] = sens

# ---------------- Bonus : Stoker ----------------
if os.path.exists(os.path.join(HERE, PREFIX, "s1000", "output.nc")):
    s, hs, exs = dam("s1000", 0.005, 0.001)
    _, par = stoker(np.array([5.0]), 6.0, 0.005, 0.001, 5.0)
    s["ecart_relatif_a_la_valeur_publiee"] = float(abs(s["L1_nonpondere"] - PUB_STOKER_L1) / PUB_STOKER_L1)
    s["parametres_solution_exacte"] = {k: float(v) for k, v in par.items()}
    Q["bonus_stoker_1000_informatif"] = s

# ---------------- Niveau 3 : fichiers de reference des auteurs ----------------
TOL_N3_REL = 1e-6  # recopie de TOLERANCES-NIVEAU-3-AVANT-EXECUTION.md
DECALAGE_TEMOIN_N3_REL = 1e-5


def niveau3(run, ref_nc):
    a = netCDF4.Dataset(os.path.join(HERE, PREFIX, run, "output.nc"))
    b = netCDF4.Dataset(os.path.join(HERE, "..", ref_nc))
    res = dict(
        grilles_identiques=bool(
            a["h"].shape == b["h"].shape
            and np.array_equal(a["x"][:], b["x"][:])
            and np.array_equal(a["y"][:], b["y"][:])
        ),
        instants_calcul=[float(v) for v in a["t"][:]],
        instants_reference=[float(v) for v in b["t"][:]],
    )
    if not res["grilles_identiques"]:
        res["verdict"] = False
        res["note"] = "grilles differentes, critere non adapte"
        return res
    tc = sorted(set(np.round(a["t"][:], 9)) & set(np.round(b["t"][:], 9)))[-1]
    ia = int(np.argmin(np.abs(a["t"][:] - tc)))
    ib = int(np.argmin(np.abs(b["t"][:] - tc)))
    h, hr = np.array(a["h"][ia]), np.array(b["h"][ib])
    seuil = TOL_N3_REL * hr.max()
    ec_h = float(np.abs(h - hr).max())
    q = {
        "hu": (h * np.array(a["u"][ia]), hr * np.array(b["u"][ib])),
        "hv": (h * np.array(a["v"][ia]), hr * np.array(b["v"][ib])),
    }
    ec_q = {k: float(np.abs(x - y).max()) for k, (x, y) in q.items()}
    seuil_q = {k: TOL_N3_REL * float(np.abs(y).max()) for k, (x, y) in q.items()}
    tem = float(np.abs((h + DECALAGE_TEMOIN_N3_REL * hr.max()) - hr).max())
    res.update(
        dernier_instant_commun=float(tc),
        max_h_ref=float(hr.max()),
        seuil_h=float(seuil),
        max_abs_ecart_h=ec_h,
        max_abs_ecart_debit=ec_q,
        seuil_debit=seuil_q,
        verdict_h=bool(ec_h <= seuil),
        verdict_debit=bool(all(ec_q[k] <= seuil_q[k] for k in q)),
        temoin_negatif=dict(
            decalage=float(DECALAGE_TEMOIN_N3_REL * hr.max()), max_abs_ecart=tem, echoue=bool(tem > seuil)
        ),
    )
    res["verdict"] = res["verdict_h"] and res["verdict_debit"]
    return res


n3a = niveau3("n3_dambreakX_4_1", "cas/n3_dambreakX_4_1/unitTest/output.nc")
n3b = niveau3("n3_dambreakX_step", "cas/n3_dambreakX_step/output/output.nc")
Q["niveau3"] = dict(
    a_dambreakX_4_1=n3a,
    b_dambreakX_step=n3b,
    verdict=bool(n3a["verdict"] and n3b["verdict"]),
    temoins_ok=bool(
        n3a.get("temoin_negatif", {}).get("echoue") and n3b.get("temoin_negatif", {}).get("echoue")
    ),
)
# ---------------- Recoupement avec l'oracle du contradicteur (informatif) ----------------
ORACLE_RITTER_800_L1_PONDERE = 1.168e-4  # m2, donne par la demande ; relu aussi dans ritter.json
ORACLE_STOKER_800_L1_PONDERE = 1.012e-4  # m2, donne par la demande
Q["recoupement_oracle_contradicteur_informatif"] = dict(
    ritter_1000_serghei_L1_pondere=Q["niveau2"]["n1000"]["L1_pondere_dx"],
    ritter_800_oracle=ORACLE_RITTER_800_L1_PONDERE,
    rapport_ritter=float(Q["niveau2"]["n1000"]["L1_pondere_dx"] / ORACLE_RITTER_800_L1_PONDERE),
    stoker_1000_serghei_L1_pondere=float(dam("s1000", 0.005, 0.001)[0]["L1_pondere_dx"]),
    stoker_800_oracle=ORACLE_STOKER_800_L1_PONDERE,
)
Q["recoupement_oracle_contradicteur_informatif"]["rapport_stoker"] = float(
    Q["recoupement_oracle_contradicteur_informatif"]["stoker_1000_serghei_L1_pondere"]
    / ORACLE_STOKER_800_L1_PONDERE
)

Q["verdict_final"] = (
    "qualifie"
    if (
        Q["niveau1"]["verdict"]
        and Q["niveau2"]["verdict"]
        and Q["temoin_negatif_niveau1"]["verdict_temoin"]
        and Q["temoin_negatif_niveau2"]["verdict_temoin"]
    )
    else "non qualifie"
)
Q["libelle_final"] = (
    "niveau 1 reussi, niveau 2 (table de l'article) echoue et conserve, "
    "niveau 3 (fichiers de reference) reussi"
    if (Q["niveau3"]["verdict"] and Q["niveau3"]["temoins_ok"])
    else "non qualifie : niveau 3 echoue ou temoin invalide"
)
if PREFIX == "":
    f1 = os.path.join(HERE, "qualification_v1_0.json")
    if os.path.exists(f1):
        Q["v1_0"] = json.load(open(f1))

        def diff(rv1, rv2, tous=True):
            a = netCDF4.Dataset(os.path.join(HERE, "v1.0", rv1, "output.nc"))
            b = netCDF4.Dataset(os.path.join(HERE, rv2, "output.nc"))
            ha, hb = np.array(a["h"][:]), np.array(b["h"][:])
            qa, qb = ha * np.array(a["u"][:]), hb * np.array(b["u"][:])
            return dict(
                max_abs_h_dernier_instant=float(np.abs(ha[-1] - hb[-1]).max()),
                max_abs_h_tous_instants=float(np.abs(ha - hb).max()),
                max_abs_hu_dernier_instant=float(np.abs(qa[-1] - qb[-1]).max()),
                max_h_v2=float(hb[-1].max()),
                ecart_relatif_h=float(np.abs(ha[-1] - hb[-1]).max() / hb[-1].max()),
                memes_instants=bool(np.array_equal(a["t"][:], b["t"][:])),
            )

        Q["ecart_v1_0_contre_v2_1_0"] = dict(
            ritter_1000=diff("r1000", "r1000"),
            dambreakX_4_1=diff("n3_dambreakX_4_1", "n3_dambreakX_4_1"),
            dambreakX_step=diff("n3_dambreakX_step", "n3_dambreakX_step"),
        )
json.dump(
    Q,
    open(os.path.join(HERE, "qualification.json" if PREFIX == "" else "qualification_v1_0.json"), "w"),
    indent=2,
    ensure_ascii=False,
)
print(
    json.dumps(
        {k: Q[k] for k in ("niveau1", "temoin_negatif_niveau1", "verdict_final")},
        indent=1,
        ensure_ascii=False,
    )
)
n2 = Q["niveau2"]
print(
    "R1000 L1 nonpond",
    c1["L1_nonpondere"],
    "rel",
    rel,
    "| R10000",
    c2["L1_nonpondere"],
    "| taux",
    tx,
    "pub",
    tx_pub,
    "| v2a",
    n2["verdict_2a"],
    "v2b",
    n2["verdict_2b"],
)
print("temoin2", Q["temoin_negatif_niveau2"]["verdict_temoin"], "t", c1["t_final"], c2["t_final"])

print(
    json.dumps(
        {k: Q[k] for k in ("niveau3", "recoupement_oracle_contradicteur_informatif", "libelle_final")},
        indent=1,
        ensure_ascii=False,
    )
)
