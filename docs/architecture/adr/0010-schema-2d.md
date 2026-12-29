# 0010. Schéma numérique du modèle 2D

**Statut** Proposée (point ouvert O1, à trancher à la porte R0). Numéro provisoire, à recaler à la fusion.

## Contexte

Le modèle 2D doit être prouvé cas par cas, sans relecteur humain, et ne pas fermer la voie de la carte graphique (cap CAP-1). L'hypothèse de départ (flux HLLC, reconstruction d'Audusse et al., CFL 0,5) a été instruite par trois moyens indépendants : sources lues, oracle écrit par le contradicteur d'après les articles, essais chiffrés. Formules : [fiche du modèle](../../science/models/shallow-water-2d.md). Sources : [bibliographie](../../science/bibliography.md). Mesures : `validation/reports/gates/r0/schema-2d/` (les chemins cités plus bas en partent).

## Décision

- Volumes finis d'ordre 1 sur grille cartésienne uniforme, une maille par pixel du terrain, inconnues `h`, `qx`, `qy` au centre, double précision sur processeur.
- Flux HLLC ; HLL gardé comme second flux pour les tests croisés. Vitesses d'onde : extrêmes des `u ± c` des deux états reconstruits, bornés par zéro.
- Reconstruction de surface de Xia et al. (`xia2017srm`), écrite en différences de cotes ; celle d'Audusse et al. reste le témoin de comparaison.
- Frottement de Manning implicite, en solution fermée, après l'étape de flux (`xia2018friction`).
- Euler explicite. Pas de temps calculé sur l'état courant : `dt = C / (ax/dx + ay/dy)`, `ax` et `ay` maxima de `abs(u) + c` et `abs(v) + c` sur toutes les mailles et tous les états de bord ; `C` strictement inférieur à 1, 0,9 par défaut. Une hauteur négative arrête le calcul : aucun écrêtage silencieux.
- Bords : état de face construit par l'invariant de Riemann sortant, flux physique de cet état appliqué à la maille ; mur par maille miroir. Une entrée fixe aussi la vitesse tangentielle.
- Seuil de hauteur sèche : convention de calcul, 1e-6 m par défaut, sans justification mesurée à ce jour ; sa sensibilité est un cas du corpus.

## Pourquoi

- Force de pente. Pour un écoulement de hauteur uniforme sur un plan incliné, les reconstructions d'Audusse et de Chen et Noelle ne captent que la fraction `1 - r/2` de la force de pente quand `r <= 1` (`r` : marche de fond par maille divisée par la hauteur d'eau) ; au-delà, `1/(2r)` pour la première et `1 - 1/(2r)` pour la seconde. La vitesse d'équilibre est sous-estimée de 5,1 % à `r = 0,2` et de 29,3 % à `r = 1`. Résultat publié (`chen2017reconstruction`), retrouvé à 4e-13 près (`essais-du-fil-science/uniforme_frottement.txt`). La reconstruction de surface rend cette vitesse exacte aux huit rapports essayés, de 0,05 à 20, par deux écritures indépendantes (`depart-reconstruction/DEPARTAGE.md`, essai T2 ; `essais-du-fil-science/recoupement.txt`). Sur une lame mince à 21 % de pente, son erreur L1 est divisée par 1,9 à 2,0 à chaque doublement de 50 à 800 mailles, alors que celle de Chen et Noelle augmente de 50 à 400 mailles avant de baisser à 800 (essai T3).
- Positivité. En 2D non fractionné et en nombres réels, la hauteur reste positive si `dt (ax/dx + ay/dy) <= 1`, reconstruction de surface comprise, et cette limite est atteinte : démontré, relu par le contradicteur, sans contre-exemple sur 400 000 croix de cinq mailles ni par optimisation (`relecture-equations/RELECTURE.md`, énoncés D1 ; relecture des fiches). En double précision, le pas à `C = 1` exactement peut donner une hauteur négative de l'ordre de 1e-16 m : d'où `C < 1`. Avec des vitesses de lit sec `u ± 2c`, un pas calculé aux centres rendrait la hauteur négative d'un tiers ; avec les vitesses retenues, le maximum aux centres majore les vitesses des faces, et l'erreur L1 sur la hauteur de quatre ruptures de barrage (400 mailles, fond plat, flux HLL) est plus faible de 0,2 à 2,5 % (essai T10).
- Bords. Une maille fantôme portant l'état de bord, passée dans le flux numérique, injecte 6,5 % de débit en trop sur un exemple : le flux physique de l'état de face impose le débit exactement (relecture des fiches).
- Carte graphique. Tout est explicite et local : une maille, ses quatre voisines et deux différences de fond par face, calculées une fois ; aucune itération ; une seule réduction globale, pour le pas de temps. Le portage, la simple précision et le saut des zones sèches restent possibles (point ouvert O9).

## Écarté

Roe augmenté (plus long à prouver ; c'est le flux du premier code tiers essayé, donc une famille différente pour les comparaisons) ; ordre 2 (point ouvert O8, essai erreur contre coût en D1) ; grilles adaptatives ou non structurées (valeur par défaut V14) ; inertie locale et schémas sans advection de quantité de mouvement (ils ne satisfont pas les relations de saut des équations complètes, donc ni ressauts ni fronts raides) ; schémas implicites.

## Ce qui reste à prouver, en D1

Positivité, stabilité et symétrie du schéma complet sur le moteur ; branches des bords (retour d'eau, régime critique, sec) ; oscillations de la reconstruction de surface en transitoire (cuve parabolique, variante avec seuil : sa variation totale dépasse celle du témoin à certains instants, pour une erreur L1 environ 6,5 fois plus faible après cinq périodes, essai T8) ; débit sur un fond rugueux sous-résolu (1,6 à 7,5 fois celui d'une grille seize fois plus fine sur les deux amplitudes essayées, pour les trois reconstructions, essai T6) ; sensibilité au seuil sec ; écart entre simple et double précision. Ces points sont des cas du corpus et des [limites publiées](../../science/limits.md).

Accord du contradicteur : refusé sur la première version de ce texte (débit imposé au bord, vitesse tangentielle, positivité en double précision), points repris ici ; seconde relecture à faire ; rôle : contradicteur ; modèle : GPT-6 (Codex) ; date : 2026-12-29.
