# Fiche de modèle : Saint-Venant 2D

| Élément | Valeur |
|---|---|
| Modèle | Écoulement à surface libre en eau peu profonde, deux dimensions horizontales, pression hydrostatique |
| Lignes du produit | F-2D-001 à F-2D-003, F-QUA-003, F-QUA-004 ([PRODUCT.md](../../PRODUCT.md)) |
| Schéma numérique | Décision d'architecture [0010, schéma 2D](../../architecture/adr/0010-schema-2d.md) |
| État | Écrite avant le moteur (phase R0). Rien n'est encore calculé par HydroFlow : les propriétés ci-dessous sont celles que le moteur devra prouver, cas par cas |
| Limites | [limits.md](../limits.md) |
| Preuves | [Matrice de validation](../validation.md), [protocole](../protocol.md) |

Cette fiche dit ce que le modèle calcule, ce qu'il suppose, où il est valide et comment il est discrétisé. Chaque affirmation qui vient de la littérature renvoie à une clé de la [bibliographie](../bibliography.md), où se lit son statut.

## 1. Ce que le modèle calcule

En chaque point d'un terrain et à chaque instant : la **hauteur d'eau** et la **vitesse moyenne** de l'eau sur cette hauteur. Il en déduit la cote de la surface, le débit à travers une section, l'étendue en eau, les instants d'arrivée et les maxima atteints.

Il ne calcule pas ce qui se passe le long de la verticale : pas de profil de vitesse, pas de pression autre que le poids de la colonne d'eau, pas de jet ni de nappe qui se décolle. Ces écoulements relèvent des [modèles locaux](../local-models.md).

## 2. Équations

Inconnues : la hauteur d'eau `h` (m), comptée sur la verticale, et les débits par unité de largeur `qx = h u`, `qy = h v` (m²/s), où `u` et `v` sont les vitesses horizontales moyennées sur la hauteur. Donnée : la cote du fond `z(x, y)` (m). La cote de la surface libre est `eta = h + z`.

```text
d(h)/dt  + d(qx)/dx + d(qy)/dy = 0
d(qx)/dt + d(qx²/h + g h²/2)/dx + d(qx qy/h)/dy = - g h dz/dx - g n² qx |q| / h^(7/3)
d(qy)/dt + d(qx qy/h)/dx + d(qy²/h + g h²/2)/dy = - g h dz/dy - g n² qy |q| / h^(7/3)
```

`g` est l'accélération de la pesanteur, `n` le coefficient de Manning (s/m^(1/3)), `|q| = sqrt(qx² + qy²)`. La première équation conserve le volume d'eau. Les deux autres sont le bilan de quantité de mouvement : à gauche l'inertie et la poussée de l'eau, à droite la pente du fond et le frottement.

Trois vitesses caractérisent l'écoulement dans une direction : `u - c`, `u` et `u + c`, avec `c = sqrt(g h)` la célérité des ondes. Le nombre de Froude `Fr = |u| / c` sépare le régime fluvial (`Fr < 1`, l'aval influence l'amont) du régime torrentiel (`Fr > 1`).

## 3. Hypothèses

| N° | Hypothèse | Ce qu'elle écarte |
|---|---|---|
| H1 | Eau de masse volumique constante, incompressible | Charge solide forte, émulsion d'air, stratification |
| H2 | Pression hydrostatique : les accélérations verticales sont négligeables devant la pesanteur | Crête de déversoir, ressaut ondulé, premiers instants d'une rupture, impact sur un obstacle |
| H3 | Vitesse horizontale uniforme sur la hauteur | Courants secondaires dans les coudes, recirculations dans le plan vertical |
| H4 | Pente du fond modérée : la hauteur est comptée sur la verticale et la vitesse est horizontale | Parois raides : les termes négligés sont de l'ordre du carré de la pente. Repère géométrique : entre la hauteur verticale et l'épaisseur normale au fond, l'écart relatif est de 0,5 % à 10 % de pente et de 4,2 % à 30 % |
| H5 | Fond fixe et imperméable | Érosion, dépôt, infiltration, brèche qui s'élargit pendant le calcul |
| H6 | Frottement de Manning, coefficient constant dans le temps | Lame très mince en écoulement laminaire, rugosité de la taille de la hauteur d'eau, végétation couchée par l'eau |
| H7 | Pas de diffusion turbulente horizontale modélisée | Les zones de recirculation derrière un obstacle sont qualitatives |
| H8 | Surface libre à une seule cote par point | Déferlement, jet, écoulement en charge sous un pont ou dans une buse |
| H9 | Ni force de Coriolis, ni vent, ni pression atmosphérique variable, ni tension de surface | Plans d'eau de très grande étendue, marées, seiches dues au vent |
| H10 | Apports d'eau par les bords et l'état initial seulement | Pluie sur la zone, sources ponctuelles, pertes : non offerts aujourd'hui |

Le repère de H4 est un calcul géométrique (`1 - 1/sqrt(1 + s²)` pour une pente `s`), pas une erreur hydraulique mesurée ; les ordres de grandeur de H2 sont des estimations classiques, non relues à une source par le projet. Ils portent le statut « hypothèse » dans la bibliographie.

## 4. Domaine de validité

Le modèle est fait pour des écoulements dont l'étendue horizontale est grande devant la profondeur : crue en rivière et en plaine, onde de rupture dans une vallée, remplissage et vidange d'une zone basse.

| Situation | Validité | Pourquoi |
|---|---|---|
| Crue lente en lit majeur, plaine inondée | Valide | Toutes les hypothèses tiennent |
| Onde de rupture loin de l'ouvrage, front sur fond sec avec frottement | Valide, avec la réserve du front (voir limites) | Le front réel est freiné par le frottement et étalé par des effets que le modèle ne résout pas |
| Ressaut hydraulique | Hauteurs conjuguées valides, forme interne non résolue ; la position dépend des conditions à l'aval et du schéma | Les relations de saut conservent masse et quantité de mouvement ; la longueur du ressaut n'est pas représentée |
| Écoulement sur un seuil, une digue, un déversoir | Hors validité sur l'ouvrage, valide à distance | H2 tombe sur la crête ; une loi d'ouvrage serait nécessaire (ligne F-2D-005, à l'étude) |
| Ruissellement en lame mince sur versant raide | À la limite : voir les limites S-3, S-4 et S-8 | H4 et H6 sont en défaut ; sur un relief qui n'est pas plan à l'échelle de la maille, la force de pente et le débit sont mal rendus quand la marche de fond par maille approche la hauteur d'eau |
| Voisinage immédiat d'un bâtiment, d'une pile | Qualitatif | H2, H3 et H7 |
| Écoulement en charge, buse, réseau | Hors validité | H8 |

Un résultat hors de ce domaine reste calculé, mais il est signalé comme tel (ligne F-QUA-007). Le moteur publie avec chaque calcul un diagnostic qui aide à le repérer : la carte du rapport `r` entre la marche de fond d'une maille à sa voisine et la hauteur d'eau (section 7).

## 5. Schéma numérique

Le schéma est fixé par la [décision 0010](../../architecture/adr/0010-schema-2d.md). Cette section en donne les formules, pour qu'un agent ou un lecteur puisse les contrôler.

Grille : une maille carrée ou rectangulaire par pixel du terrain, de côtés `dx` et `dy`. Chaque maille porte `h`, `qx`, `qy` et la cote du fond `z`. Un pas de temps traite d'abord toutes les faces, puis toutes les mailles. Les formules sont écrites pour une face entre une maille `G` (à gauche, dans le sens des x croissants) et une maille `D` ; en y, les rôles de `u` et de `v` s'échangent.

### 5.1. Grandeurs de fond, calculées une fois

Le fond étant fixe, chaque face reçoit deux différences, calculées une seule fois avant le calcul :

```text
dz = zD - zG                                    marche de fond de la face
pK = minmod(zK - zK_amont, zK_aval - zK)        pente limitée du fond dans la maille K, dans la direction de la face
db = dz - (pG + pD) / 2                         saut du fond interpolé, nul sur un plan incliné
minmod(a, b) = 0 si a b <= 0, sinon celui de a et b qui a la plus petite valeur absolue
```

Toutes ces grandeurs se calculent à partir de différences de cotes entre mailles voisines : le schéma ne lit ensuite que `h`, `dz` et `db`, jamais la somme `h + z` ni une cote absolue. Cette écriture en différences est due au projet ; elle est égale, en nombres réels, à l'écriture en cotes de `xia2017srm` (identité redérivée par le contradicteur ; écart de l'ordre de l'arrondi sur des tirages aléatoires, avec un témoin négatif). En double précision elle ne dépend pas de l'altitude de référence, à condition d'écrire `db` comme ci-dessus : la forme `(zD - pD/2) - (zG + pG/2)` perd cette propriété aux très grandes cotes (contre-exemple du contradicteur). La précision des cotes du terrain fourni reste une limite propre aux données.

### 5.2. Reconstruction de surface

```text
delta = hD - hG + dz                            différence de cote de surface
sG = max(0, min(dz - db, delta))                relèvement de la surface côté G
sD = max(0, min(db - dz, -delta))               relèvement côté D
m  = max(sG, dz + sD)                           cote du fond de face, comptée depuis zG
hG* = max(0, hG - (m - sG))
hD* = max(0, hD - (m - dz - sD))
```

Les vitesses sont celles des mailles : `uG = qxG / hG`, `vG = qyG / hG` si `hG > h_sec`, sinon zéro, et de même pour `D` (`xia2017srm`, éq. 24 à 31). Une trace reconstruite sèche (`h* = 0`) ne porte ni débit ni vitesse : sa vitesse est prise nulle dans la section 5.3. Par construction `0 <= h* <= h`, y compris en double précision avec cette écriture soustractive.

### 5.3. Flux HLLC

Avec `cG = sqrt(g hG*)`, `cD = sqrt(g hD*)` et le flux physique `F(h, u, v) = (h u, h u² + g h²/2, h u v)` :

```text
uG, vG remplacés par 0 si hG* = 0 ; uD, vD remplacés par 0 si hD* = 0
SG = min(0, uG - cG, uD - cD)        SD = max(0, uG + cG, uD + cD)
si SD - SG = 0 : flux nul (les deux traces sont sèches)
masse et quantité de mouvement normale (k = 1, 2) :
    F*_k = (SD F_k(G*) - SG F_k(D*) + SG SD (U_k(D*) - U_k(G*))) / (SD - SG)
quantité de mouvement tangentielle :
    F*_3 = F*_1 vG  si F*_1 >= 0,  F*_1 vD  sinon
```

`U = (h, h u)` désigne l'état conservé reconstruit. Le flux de masse est celui de HLL ; la vitesse tangentielle est transportée par le débit de masse, depuis la maille d'où vient l'eau, ce qui équivaut au choix selon le signe de la vitesse de contact de la formulation classique évaluée avec les mêmes vitesses d'onde (`toro2001shock`, repris par `xia2017srm`, annexe A ; équivalence redérivée et contrôlée sur 250 000 faces par le contradicteur). `SG` et `SD` sont des vitesses numériques, choisies pour être majorées par celles des centres ; elles ne bornent pas les ondes exactes (le front d'une eau au repos devant un lit sec avance à `2c`), et diffèrent des estimations de l'annexe A de `xia2017srm`. Le flux HLL de comparaison applique la formule de `k = 1, 2` à la troisième composante.

### 5.4. Force de pente et mise à jour

Chaque face donne un flux à chacune de ses deux mailles. La force de pente y est incluse :

```text
DbG = max(0, min(db, m - hG))         si hD > h_sec,   max(0, m - hG)        sinon
DbD = max(0, min(-db, m - dz - hD))   si hG > h_sec,   max(0, m - dz - hD)   sinon

flux vu de G : FG = F* + (0, g/2 (hG + hG*) (m - DbG), 0)
flux vu de D : FD = F* + (0, g/2 (hD + hD*) (m - dz - DbD), 0)

U_i(n+1) = U_i(n) - dt/dx [ FG(face est) - FD(face ouest) ] - dt/dy [ idem en y ]
```

(`xia2017srm`, éq. 32 à 34.) Le test `hD > h_sec` porte sur la hauteur au centre de la maille voisine ; l'article emploie le même test avec son propre seuil (1e-10 m). Sur un lac au repos, y compris au bord d'une île, les deux flux d'une maille se compensent exactement. Pour un écoulement de hauteur uniforme sur un plan incliné, au-dessus du seuil sec, les deux traces valent `h` partout et la force nette est la force de pente exacte `g h dz`. Cette exactitude ne s'étend pas à un état mouillé quelconque, ni à un fond qui n'est pas plan (limite S-4).

### 5.5. Frottement

Après l'étape de flux, qui donne `h` et un débit intermédiaire `q°`, le frottement est résolu maille par maille sous forme implicite. L'équation `q + a |q| q = q°`, avec `a = dt g n² / h^(7/3)`, a une solution fermée :

```text
q = q° * 2 / (1 + sqrt(1 + 4 a |q°|))        pour h > h_sec ;   q = 0 sinon
```

Le même facteur, compris entre 0 et 1, s'applique à `qx` et à `qy` (`xia2018friction`, éq. 34 ; résidu contrôlé par calcul formel). Le frottement ne peut ni inverser ni accélérer le débit intermédiaire.

### 5.6. Pas de temps

```text
ax = max sur toutes les mailles et tous les états de bord de abs(u) + sqrt(g h)
ay = max de abs(v) + sqrt(g h)
dt = C / (ax/dx + ay/dy)          C < 1, valeur par défaut 0,9
si ax = ay = 0 (aucune eau) : aucun flux, le pas est celui que demande la sortie suivante
```

Le pas est calculé sur l'état courant, avant les flux. Les vitesses d'onde des faces sont majorées par `ax` et `ay` parce que `h* <= h`. En nombres réels la hauteur reste positive jusqu'à `C = 1` inclus, et cette limite est atteinte ; en double précision, un calcul à `C = 1` exactement peut donner une hauteur négative de l'ordre de l'arrondi (1e-16 m) : `C` est donc strictement inférieur à 1, et la valeur par défaut garde 10 % de marge. Une hauteur négative, si elle apparaît malgré tout, arrête le calcul avec l'état « échoué » : elle n'est jamais ramenée à zéro en silence, ce qui fausserait le bilan de volume.

### 5.7. Propriétés et leur preuve

| Propriété | Énoncé | Preuve aujourd'hui | Cas qui la prouvera sur le moteur |
|---|---|---|---|
| Conservation du volume | La somme des `h` ne change que par les bords | Construction (un flux par face) | Conservation du volume |
| Équilibre au repos | Un lac au repos, îles comprises, reste au repos à l'arrondi près | `xia2017srm` ; calcul formel du contradicteur ; deux écritures indépendantes (écart de cote inférieur à 2e-15 m sur 1000 pas) | Lac au repos immergé, lac au repos avec île |
| Positivité | En nombres réels, `h` reste positif ou nul si `C <= 1`, reconstruction de surface comprise | Dérivation du projet, refaite par le contradicteur ; 400 000 croix de cinq mailles avec le schéma complet et une recherche par optimisation, sans contre-exemple ; la limite est atteinte, et franchie de l'arrondi en double précision à `C = 1` | Rupture sur fond sec, Thacker, robustesse |
| Force de pente exacte pour un écoulement uniforme sur un plan | Vitesse d'équilibre égale à la vitesse normale de Manning | Deux écritures indépendantes, huit rapports `r` de 0,05 à 20, hauteur au-dessus du seuil sec | Écoulement uniforme |
| Frottement sans inversion | Facteur entre 0 et 1 | Calcul formel | Mise au repos d'une lame mince |
| Ordre de précision | Ordre formel 1 sur solution lisse. Sur solution discontinue, l'ordre observé en norme L1 est inférieur à 1 ; pour une discontinuité transportée (vitesse tangentielle), la littérature attend 1/2 (`banks2008convergence`) | Oracle 1D du contradicteur, ruptures de barrage de 200 à 800 mailles : 0,65 à 0,84 sur la hauteur, 0,60 au plus bas sur le débit | Onde simple, convergence sur les solutions analytiques |

Ce que le schéma ne garantit pas : une inégalité d'entropie entièrement discrète (`audusse2004hydrostatic` en donne un contre-exemple pour sa propre reconstruction), la préservation d'un écoulement permanent avec débit, la symétrie bit à bit, la stabilité des vitesses dans une lame très mince. Le théorème de positivité porte sur la hauteur seulement. Voir les [limites](../limits.md).

## 6. Conditions aux limites

Un bord est traité par un **état de face** : l'état de l'eau sur la face du bord, construit à partir de la maille intérieure voisine et de la grandeur imposée. Le flux appliqué à la maille est le **flux physique** de cet état, `F(h_b, un_b, ut_b)` de la section 5.3 écrit dans le repère de la normale, et non le flux numérique entre la maille et une maille fantôme : ainsi le débit qui entre est exactement le débit imposé. Le fond de la face est celui de la maille (`dz = 0`, `db = 0`).

Notations : `nu` est la normale sortante, `un` la vitesse selon `nu` (positive quand l'eau sort), `ut` la vitesse tangentielle, `c = sqrt(g h)`. L'invariant employé est `J = un_i + 2 c_i`, porté par l'onde qui va de l'intérieur vers le bord quand la géométrie est gelée et les termes sources négligés sur la demi-maille.

| Type | Données imposées | État de face | Condition de validité |
|---|---|---|---|
| Mur | Aucune | Maille fantôme miroir : `h_b = h_i`, `un_b = - un_i`, `ut_b = ut_i`, passée dans le flux numérique ; le flux de masse et le flux tangentiel sont nuls | Toujours |
| Sortie libre | Aucune | État de face égal à l'état intérieur | Exact en régime torrentiel sortant ; fermeture approchée en régime fluvial, à signaler |
| Niveau imposé | `h_b` (ou la cote `eta_b`) | `un_b = J - 2 c_b` ; `ut_b = ut_i` si l'eau sort, `ut_b` imposée si elle entre | Régime fluvial au bord : `c_b < J < 3 c_b` |
| Débit entrant imposé | Débit normal `q_b > 0` par unité de largeur, et vitesse tangentielle `ut_b` | `h_b` est l'unique racine de `- q_b / h_b + 2 sqrt(g h_b) = J`, puis `un_b = - q_b / h_b` | Régime fluvial au bord : `h_b > (q_b² / g)^(1/3)` |
| Entrée torrentielle | `h_b`, `q_b` et `ut_b` | Les trois sont imposées | Régime torrentiel entrant |

La fonction `h_b -> - q_b / h_b + 2 sqrt(g h_b)` est strictement croissante de moins l'infini à plus l'infini : la racine existe et elle est unique. Elle n'est pas toujours fluviale (contre-exemple du contradicteur : `h_i = 1 m`, au repos, `q_b = 30 m²/s`). Après calcul, le régime de l'état de face est donc contrôlé ; s'il contredit la condition de validité, le moteur le signale dans les avertissements du calcul et ne change pas de type de bord de lui-même.

En 2D, une entrée demande une donnée de plus qu'en 1D : la vitesse tangentielle est transportée par l'écoulement, elle vient donc de l'extérieur quand l'eau entre. Sa valeur par défaut est zéro (écoulement entrant normal au bord) ; comme toute valeur par défaut, elle est visible et modifiable. Les cas de retour d'eau par une sortie, de passage par le régime critique au bord et de bord sec sont des branches à écrire et à prouver avec le moteur (phase D1).

Ces formules ont été dérivées par le projet et relues par le contradicteur (existence, unicité, signes sur 2 048 normales). Le contradicteur a montré qu'une maille fantôme portant l'état ci-dessus, passée dans le flux numérique, injecte 6,5 % de débit en trop sur un exemple (1,065 m²/s pour 1 m²/s imposé) : c'est la raison de l'état de face.

## 7. Diagnostics publiés avec chaque calcul

| Diagnostic | Définition | Ce qu'il dit |
|---|---|---|
| Bilan de volume | Volume final, moins volume initial, moins volume entré, plus volume sorti, rapporté au plus grand des volumes présent et échangé ; écart absolu quand ce volume est nul | Un écart au-delà de l'arrondi signale une erreur du moteur, pas de la physique |
| Hauteur minimale | Plus petite hauteur rencontrée sur tout le calcul | Elle ne doit jamais être négative |
| Pas de temps | Minimum, médiane, nombre de pas | Un pas qui s'effondre signale une lame mince rapide ou une donnée de terrain douteuse |
| Rapport de marche `r` | Pour chaque maille mouillée, la plus grande différence de cote de fond avec une voisine, divisée par la hauteur d'eau ; carte du maximum dans le temps et part du volume concernée | Indicateur grossier des zones où le relief n'est pas résolu par rapport à la lame d'eau (limites S-3 et S-4). Deux faces de même `r` peuvent se comporter différemment selon la forme du fond |
| Nombre de Froude maximal | Par maille, avec la norme de la vitesse | Où l'écoulement a été torrentiel. Il ne suffit pas à annoncer un ressaut, qui dépend aussi de l'aval |

## 8. Paramètres et valeurs par défaut

Aucune valeur par défaut n'est cachée : chacune est visible, justifiée et modifiable ([PRODUCT.md](../../PRODUCT.md), constante 4).

| Paramètre | Valeur par défaut | Justification |
|---|---|---|
| Pesanteur `g` | 9,81 m/s² | Valeur des solutions analytiques de référence (`delestre2013swashes`) |
| Coefficient de Manning `n` | Aucune : l'utilisateur le fournit, par zone | Le frottement dépend du terrain ; une valeur unique par défaut serait une décision prise à la place de l'ingénieur. L'interface propose des valeurs de la littérature, avec leur source |
| Nombre de CFL | Fixé par la décision 0010 | Limite de positivité du schéma |
| Seuil de hauteur sèche | Fixé par la décision 0010 | Convention de calcul, étudiée par un cas de sensibilité |

Vérification : écrite par le fil science (Claude Fable) le 29 décembre 2026 ; sections 2, 5 et 6 relues par le contradicteur (Codex, GPT-6) le même jour, par dérivation, par programme avec témoins négatifs et par retour aux articles ; il a refusé son accord sur trois points (calcul de `db`, positivité en double précision, débit imposé et vitesse tangentielle au bord), tous repris dans ce texte ; seconde relecture à faire ; domaine de validité non relu par un hydraulicien.
