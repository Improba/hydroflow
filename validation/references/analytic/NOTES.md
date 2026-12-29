# Notes de rédaction des solutions analytiques

Lot R-B2, étape 1. Rédigé le 29/12/2026 par un agent (Claude, Opus), sans le moteur et sans le logiciel SWASHES (ni lu, ni téléchargé). Ces notes disent, pour chaque module, ce qui a été lu à la source, ce qui a été dérivé et ce qui n'a pas été vérifié. Elles servent au contradicteur, qui écrira les programmes de résidu d'après l'article et non d'après ces modules.

## Source ouverte

| Élément | Valeur |
|---|---|
| Article | Delestre, Lucas, Ksinant, Darboux, Laguerre, Vo, James, Cordier, « SWASHES: a compilation of Shallow Water Analytic Solutions for Hydraulic and Environmental Studies », clé `delestre2013swashes` |
| Version | arXiv:1110.0288v7, déposée le 21/01/2016 (page `https://arxiv.org/abs/1110.0288v7`, historique v1 à v7 vérifié) |
| Fichier lu | `https://arxiv.org/pdf/1110.0288v7`, 40 pages, SHA-256 `a8db1868177525ce469ac9e3a221f86c4a48ca515c8f9625d8f280a8747c24f4` |
| Mode de lecture | Texte extrait, puis pages 8, 9, 11, 12, 13, 14, 23, 24 et 27 relues en image pour les formules (l'extraction de texte brouille les fractions) |
| Thacker (1981), J. Fluid Mech. 107 | Non ouvert (accès payant). Les deux solutions de Thacker ont été recoupées par calcul formel (voir plus bas) |

Constante commune : g = 9,81 m/s² (section 2.1, p. 3). Loi de Manning : Sf = n² Q|Q| / h^(10/3) (section 2.1, p. 4).

## Recoupement par calcul formel, hors dépôt

Un script sympy jetable (dans le dossier temporaire de la session, non versé) a injecté dans les équations de Saint-Venant 2D sans frottement les formules de l'article telles que recopiées ici, pour les deux solutions de Thacker : résidus de masse et de quantité de mouvement identiquement nuls. Il a aussi vérifié que q(t) = q0 / (1 + k q0 t) résout dq/dt = -g n² q² / h^(7/3). Ce recoupement ne remplace pas le programme de résidu du contradicteur, et les tests du dossier n'en contiennent aucun, comme demandé.

## Méthode commune des moyennes de maille

Chaque maille est découpée aux abscisses de `DISCONTINUITIES(t)`. Sur chaque morceau, Gauss-Legendre à 10 et 20 points ; un morceau est accepté si les deux résultats diffèrent de moins de 1e-14 (relatif à la valeur ou à l'échelle du champ), sinon il est coupé en deux. La solution étant régulière sur chaque morceau, l'erreur réelle est très inférieure à 1e-12. Les tests vérifient que la moyenne d'une maille égale celle de ses deux moitiés à 1e-12 près, et que l'écart moyenne-point décroît comme dx² dans les zones lisses. Pour Stoker et Ritter, la solution est polynomiale par morceaux et la quadrature est exacte.

En 2D (Thacker), l'intégrale en y sur la partie mouillée de chaque ligne est exacte (Gauss à 3 points, intégrande polynomial de degré au plus 3 en y), et l'intégrale extérieure se fait en angle, x = xd + R cos θ, ce qui supprime la singularité en racine carrée au bord du disque. Le découpage se fait aux angles où le rivage coupe les bords y de la maille. Un test compare une maille traversée par le rivage à une double intégrale `scipy.integrate.quad` indépendante.

## Par module

### stoker.py : rupture sur fond mouillé

- Lu à la source : section 4.1.1, p. 22-23. Formules sans numéro : h, u par morceaux, xA, xB, xC, équation de cm. Paramètres hl = 0,005 m, hr = 0,001 m, x0 = 5 m, L = 10 m, T = 6 s.
- Choisi par moi : l'article ne dit pas quelle racine de l'équation en cm retenir. On prend celle de ]sqrt(g hr), sqrt(g hl)[ (encadrement par changement de signe, unique sur cet intervalle pour ces paramètres). Valeur : cm = 0,15783248670694990, hm = 0,0025393571722833 m. Au point x = xC, on renvoie l'état de droite.
- Contrôlé : relations de Rankine-Hugoniot de masse et de quantité de mouvement au choc (1e-12), continuité en xA et xB, conservation de la masse.

### ritter.py : rupture sur fond sec

- Lu à la source : section 4.1.2, p. 23-24, formules sans numéro. hl = 0,005 m, x0 = 5 m, L = 10 m, T = 6 s.
- Précisé par moi : u = 0 là où h = 0 (en xB, la formule donne u = 2 sqrt(g hl) avec h = 0, ce qui ne change pas q).

### bump.py : écoulements sur une bosse

- Lu à la source : section 3.1, p. 6-10. Fond (p. 8), Bernoulli (8), cubiques de 3.1.3 et 3.1.4, système (10) de 3.1.5, hauteur critique (6). Cas : fluvial q0 = 4,42, hL = 2 ; transcritique q0 = 1,53 ; avec choc q0 = 0,18, hL = 0,33.
- Dérivé par moi : la factorisation E(h) - E(hc) = (h - hc)² (2h + hc) / (2h²), avec E(h) = q0²/(2gh²) + h, qui donne une équation bien conditionnée par branche, y compris au point critique x = 10. Les tests vérifient que la cubique de l'article est satisfaite à 1e-13 près.
- Calculé (l'article ne donne pas de valeur) : position du ressaut x_s = 11,665618384315364 m, h1 = 0,0759703 m, h2 = 0,2593218 m.
- Ambiguïtés : en 3.1.4, la condition aval h = 0,66 m ne vaut que « tant que l'écoulement est fluvial » ; la solution exacte est torrentielle à l'aval (h(25) = 0,40578 m), la condition aval ne s'applique donc pas à l'état final. Le fond a des dérivées discontinues en x = 8 et x = 12 : ces points figurent dans `DISCONTINUITIES`.

### macdonald.py : canal avec frottement de Manning

- Lu à la source : section 3.2, équation (11) ; 3.2.1 équations (12) et (13) ; 3.2.2 trois cas sans numéro. Cas codés : `subcritical_1000` (n = 0,033), `supercritical_1000` (q = 2,5, n = 0,04), `jump_100` (n = 0,0328, ressaut en 200/3), `supercritical_100` (n = 0,03), `transcritical_100` (n = 0,0328). Seule la loi de Manning est codée (pas Darcy-Weisbach).
- Dérivé par moi : z(x) = z(b) + E(b) - E(x) + ∫ₓᵇ n² q² / h^(10/3) ds sur chaque morceau régulier. Seule l'intégrale du frottement est calculée par quadrature ; un test la compare à `scipy.integrate.quad`.
- Ambiguïtés :
  - Constante de la topographie non fixée par l'article : convention z(L) = 0.
  - Le polynôme de `jump_100` porte a1 devant X⁴ et devant X³ (p. 13) : recopié tel quel.
  - a4 = 1,4305 est arrondi : avec cette valeur, Rankine-Hugoniot au ressaut n'est pas exact (écart relatif de quantité de mouvement -4,8e-7). **a4 recalculé** par Rankine-Hugoniot : 1,4305008740430605. La valeur publiée reste dans les paramètres et peut être rétablie (`params("jump_100", use_published_a4=True)`). a1, a2, a3 sont gardés tels que publiés (ils ne portent aucune contrainte exacte, la topographie étant déduite de h).
  - Le cas supercritique de 1000 m garde le facteur (4/g)^(1/3) avec q = 2,5 (comme dans l'article).
  - Non codés : 1000 m fluvial-torrentiel (tanh), 1000 m torrentiel-fluvial, 5000 m périodique.
- Point d'interface : le fichier CSV ne porte que `x_center,h,q` (format du README). Le fond se lit par `bed(x, case)` : la fiche du cas doit dire comment le moteur l'échantillonne (point ou moyenne).

### uniform_flow.py : écoulement uniforme

- Pas de section dans SWASHES. Dérivé par moi de (11) à h et q constants : S = n² q² / h^(10/3), soit h = (n q / sqrt(S))^(3/5).
- Paramètres choisis par moi, hors article : q = 1 m²/s, n = 0,03, S = 1e-3, L = 100 m, z = S (L - x). Hauteur normale 0,96889 m. À confirmer par la fiche du cas A9.

### friction_decay.py : mise au repos d'une lame

- Pas de section dans SWASHES. Dérivé par moi du système (2) et de la loi de Manning : h constant, dq/dt = -k q|q|, k = g n² / h^(7/3), q(t) = q0 / (1 + k |q0| t). Contrôlé contre une intégration numérique indépendante (DOP853, 1e-9).
- Paramètres choisis par moi : h = 0,05 m, q0 = 0,05 m²/s, n = 0,03, L = 10 m, T = 10 s. La solution n'est exacte que sur un domaine périodique ou fermé avec état uniforme : à dire dans la fiche du cas A10.

### thacker_planar.py : surface plane dans un paraboloïde

- Lu à la source : section 4.2.2, « Planar surface in a paraboloid », p. 27 ; fond (17). a = 1 m, h0 = 0,1 m, η = 0,5, L = 4 m ; l'article prend T = 3 périodes, le lot demande une période (fichier de données à t = 2π/ω = 4,4857014654663736 s).
- Précisé par moi : troncature h = 0, u = v = 0 hors de la zone mouillée (non écrite dans l'article).
- Dérivé par moi : h = (h0/a²)(a² - (X - η cos ωt)² - (Y - η sin ωt)²), disque mouillé de rayon a, volume π h0 a² / 2. `exact` recopie la formule de l'article, `cell_average` utilise la forme développée ; un test vérifie qu'elles coïncident.
- `DISCONTINUITIES(t)` renvoie `[("circle", xc, yc, R)]` : le README parle d'abscisses, ce qui n'a pas de sens en 2D.

### thacker_radial.py : solution radiale

- Lu à la source : même section, « Radially-symmetrical paraboloid », p. 27 ; figure 4. a = 1 m, r0 = 0,8 m, h0 = 0,1 m, L = 4 m, T = 3 périodes (valeur par défaut du fichier de données).
- Dérivé par moi : h = h0 (α - β r²/a²), rayon mouillé R = a sqrt(α/β), volume constant.
- **Ambiguïté de l'article** : r0 est décrit comme la distance du centre au rivage initial, mais avec A = (a² - r0²)/(a² + r0²) le rivage initial est en sqrt(a r0) = 0,894 m. Le module suit la formule de A telle qu'écrite ; un test le fixe.

### simple_wave.py : onde simple lisse

- Pas de section dans SWASHES. Dérivé par moi des valeurs propres u ∓ sqrt(gh) (section 2.2) et des invariants de Riemann : u - 2c = -2c0 partout, caractéristiques droites x = x0 + (3c(x0) - 2c0) t, t_b = -1 / min λ'(x0).
- Paramètres : h0 = 1 m, a = 0,2 (consigne), xc = 7 m, w = 1 m, L = 20 m (choisis pour que les bords restent au repos à la précision machine). t_b = 1,3128564681901336 s ; le fichier de données est à 0,5 t_b.
- Contrôlé : invariant constant, caractéristiques suivies, conservation de la masse, refus pour t >= t_b.

## Fichiers de données

Régénération depuis `validation/references/` (le contrôle `sha256sum -c` se fait depuis `analytic/data/`) :

```
python -m analytic.stoker --cells 400 --time 6 --out analytic/data/stoker.csv
python -m analytic.ritter --cells 400 --time 6 --out analytic/data/ritter.csv
python -m analytic.bump --case {subcritical,transcritical,shock} --cells 400 --out analytic/data/bump_<cas>.csv
python -m analytic.macdonald --case {subcritical_1000,supercritical_1000,jump_100,supercritical_100,transcritical_100} --cells 400 --out analytic/data/macdonald_<cas>.csv
python -m analytic.uniform_flow --cells 400 --out analytic/data/uniform_flow.csv
python -m analytic.friction_decay --cells 400 --time 10 --out analytic/data/friction_decay.csv
python -m analytic.simple_wave --cells 400 --out analytic/data/simple_wave.csv          # t = 0,5 t_b
python -m analytic.thacker_planar --cells 100 --out analytic/data/thacker_planar.csv    # une période
python -m analytic.thacker_radial --cells 100 --out analytic/data/thacker_radial.csv    # trois périodes
```

Deux générations successives donnent les mêmes empreintes (numpy 2.6.0, scipy 1.18.1). Les empreintes peuvent changer avec une autre version de numpy ou de scipy, au dernier chiffre des valeurs.
