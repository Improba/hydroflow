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

Pour une direction de normale unitaire `nu`, poser `un = (u, v) · nu` et `c = sqrt(g h)`. Les vitesses caractéristiques sont `un - c`, `un` et `un + c`. L'échange d'information au bord dépend du nombre de Froude normal `abs(un)/c`, fluvial en dessous de 1 et torrentiel au-dessus de 1. Le diagnostic global emploie la norme de la vitesse, `Fr = sqrt(u² + v²)/c`. Ces rapports concernent les mailles en eau.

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

Le schéma est proposé dans la [décision 0010](../../architecture/adr/0010-schema-2d.md). Cette section en donne les formules, pour qu'un agent ou un lecteur puisse les contrôler.

Grille : une maille carrée ou rectangulaire par pixel du terrain, de côtés `dx` et `dy`. Chaque maille porte `h`, `qx`, `qy` et la cote du fond `z`. Un pas de temps traite d'abord toutes les faces, puis toutes les mailles. Les formules sont écrites pour une face entre une maille `G` (à gauche, dans le sens des x croissants) et une maille `D` ; en y, les rôles de `u` et de `v` s'échangent.

### 5.1. Grandeurs de fond, calculées une fois

Le fond étant fixe, chaque face reçoit deux différences, calculées une seule fois avant le calcul :

```text
dz = zD - zG                                    marche de fond de la face
pK = minmod(zK - zK_amont, zK_aval - zK)        pente limitée du fond dans la maille K, dans la direction de la face
db = dz - (pG + pD) / 2                         saut du fond interpolé, nul sur un plan incliné
minmod(a, b) = 0 si a b <= 0, sinon celui de a et b qui a la plus petite valeur absolue
```

Toutes ces grandeurs se calculent à partir de différences de cotes entre mailles voisines : le schéma ne lit ensuite que `h`, `dz` et `db`, jamais la somme `h + z` ni une cote absolue. Cette écriture en différences est due au projet ; elle est égale, en nombres réels, à l'écriture en cotes de `xia2017srm` (identité redérivée par le contradicteur ; écart de l'ordre de l'arrondi sur des tirages aléatoires, avec un témoin négatif). En double précision le résultat est invariant si la translation conserve les différences représentées et si l'on écrit `db` comme ci-dessus : la forme `(zD - pD/2) - (zG + pG/2)` perd cette propriété aux très grandes cotes (contre-exemple du contradicteur). La précision des cotes du terrain fourni reste une limite propre aux données.

Pour la première et la dernière face intérieure, le minmod demande une différence extérieure. On répète la dernière différence disponible, ce qui prolonge le fond de façon affine dans la direction considérée, sans former une cote extérieure. Avec une seule maille dans cette direction, la pente est nulle. Cela concerne aussi les extrémités contre un mur. Dans un essai périodique les voisins sont ceux du côté opposé, avec le décalage de cote prescrit pour la période. La jonction se traite comme une face intérieure.

### 5.2. Reconstruction de surface

**Marche émergée.** Avant de calculer la différence de surface, si `hD = 0` et `dz >= hG`, poser directement `hG* = hD* = 0` et les flux de la section 5.4 `FG = (0, g hG²/2, 0)`, `FD = (0, 0, 0)`. Si `hG = 0` et `-dz >= hD`, échanger G et D. Ces tests portent sur le sec strict. Ne pas remplacer `0` par `h_sec`. Ne pas rajouter la source de pente après cette branche.

Cette écriture évite une annulation en binaire64 ([contre-exemples](../../../validation/reports/gates/r0/schema-2d/bords-et-positivite/shore.json)). En nombres réels elle est identique aux formules générales, quelle que soit la vitesse. Pour D sec, `delta = dz - hG >= 0` entraîne `sD = 0` et `sG <= delta`, d'où `m = dz` et les deux traces nulles. Le flux homogène est nul et `DbG = dz - hG` laisse exactement la pression de G. Le cas opposé s'obtient par symétrie.

**Autres faces.**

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

`U = (h, h u)` désigne l'état conservé reconstruit. Le flux de masse est celui de HLL ; la vitesse tangentielle est transportée par le débit de masse, depuis la maille d'où vient l'eau, ce qui équivaut au choix selon le signe de la vitesse de contact de la formulation classique évaluée avec les mêmes vitesses d'onde (`toro2001shock`, repris par `xia2017srm`, annexe A ; équivalence redérivée et contrôlée sur 250 000 faces par le contradicteur). `SG` et `SD` sont des vitesses numériques, choisies pour être majorées par celles des centres ; elles ne bornent pas les ondes exactes (le front de Ritter sur fond plat et sec, sans frottement et avec amont au repos, avance à `2c`), et diffèrent des estimations de l'annexe A de `xia2017srm`. Le flux HLL de comparaison applique la formule de `k = 1, 2` à la troisième composante.

### 5.4. Force de pente et mise à jour

Chaque face donne un flux à chacune de ses deux mailles. La force de pente y est incluse :

```text
DbG = max(0, min(db, m - hG))         si hD > h_sec,   max(0, m - hG)        sinon
DbD = max(0, min(-db, m - dz - hD))   si hG > h_sec,   max(0, m - dz - hD)   sinon

flux vu de G : FG = F* + (0, g/2 (hG + hG*) (m - DbG), 0)
flux vu de D : FD = F* + (0, g/2 (hD + hD*) (m - dz - DbD), 0)

U_i(n+1) = U_i(n) - dt/dx [ FG(face est) - FD(face ouest) ] - dt/dy [ idem en y ]
```

(`xia2017srm`, éq. 32 à 34.) Le test `hD > h_sec` porte sur la hauteur au centre de la maille voisine ; l'article emploie le même test avec son propre seuil (1e-10 m). Sur un lac au repos, y compris au bord d'une île, les flux opposés d'une maille se compensent en nombres réels si les bords sont compatibles avec le repos (section 6). Pour un écoulement de hauteur uniforme sur un plan incliné, au-dessus du seuil sec, les deux traces intérieures valent `h`. Pour une marche signée constante `dz` selon x, le taux de variation de `qx` dû au relief vaut alors `-g h dz/dx`. La section 6 donne la correction nécessaire pour étendre ce résultat aux bords ouverts. Cette exactitude ne s'étend pas à un état mouillé quelconque, ni à un fond qui n'est pas plan (limite S-4).

### 5.5. Frottement

Après l'étape de flux, qui donne `h` et un débit intermédiaire `q°`, le frottement est résolu maille par maille sous forme implicite. L'équation `q + a |q| q = q°`, avec `a = dt g n² / h^(7/3)`, a une solution fermée :

```text
q = q° * 2 / (1 + sqrt(1 + 4 a |q°|))        pour h > h_sec ;   q = 0 sinon
```

Le même facteur, compris entre 0 et 1, s'applique à `qx` et à `qy` (`xia2018friction`, éq. 34 ; résidu contrôlé par calcul formel). Le frottement ne peut ni inverser ni accélérer le débit intermédiaire.

### 5.6. Pas de temps

```text
E = tous les centres et toutes les traces de bord au début du pas
ax = max sur E de abs(u) + sqrt(g h)
ay = max sur E de abs(v) + sqrt(g h)
dt = C / (ax/dx + ay/dy)          0 < C < 1, valeur par défaut 0,9
```

Les vitesses sont exprimées dans les axes de la grille, même pour les traces. Une vitesse tangentielle imposée sur une face en x peut fixer `ay`. Recalculer les traces et les deux maxima à chaque pas. Les données temporelles sont prises au début du pas d'Euler. Le pas est borné par la prochaine rupture des données ou échéance demandée. Si les deux maxima sont nuls, tous les flux sont nuls et cette échéance fixe le pas.

**Preuve en nombres réels.** Soit `f` le flux de masse d'une face compté vers l'extérieur de la maille `i`. Dans sa direction, `a` désigne `ax` ou `ay` et `w` la composante sortante de la vitesse de la maille. Pour tous les flux admis à la section 6 et pour les faces intérieures,

```text
max(f, 0) <= h_i (a + w)/2.
```

- À une face HLL ou HLLC, le terme d'entrée est de signe favorable. Si la trace intérieure est sèche, sa contribution à la sortie est nulle. Sinon, avec `P = SD` et `M = -SG` dans le repère sortant, la sortie est majorée par `h_i* P (w+M)/(P+M)`. On a `-M <= w <= P` et `0 <= P,M <= a` grâce à `h* <= h`. Le coefficient est croissant en `P` et en `M` sur ce domaine, donc au plus `(a+w)/2`. Cela couvre les ondes de même signe. Si `P+M = 0`, le flux est nul.
- Au mur et pour une entrée, la partie sortante est nulle. En sortie libre par copie, `f = h_i w` satisfait la borne car `w <= a`.
- Au niveau imposé, seuls les états intérieurs et de face fluviaux actifs sont admis. Avec `p = w/c_i` et `x = c_b/c_i`, le flux en sortie vérifie `f/(h_i c_i) = x²(p+2-2x) <= (p+2)³/27`, le maximum pour `x >= 0` étant atteint en `x = (p+2)/3`. Pour `-1 < p <= 0` cette borne est au plus `8/27 < 1/2`. Pour `0 <= p < 1` sa dérivée en `p` est au plus 1, donc elle est inférieure à `1/2 + p`. Dans les deux cas `a >= c_i (1 + abs(p))` donne la borne annoncée. Elle ne s'étend pas à une maille torrentielle soumise à un niveau arbitraire.

La somme des sorties divisées par les longueurs de maille est donc au plus `h_i (ax/dx + ay/dy)`, puisque les `w` des faces opposées s'annulent dans le majorant. D'où `h_i(n+1) >= (1-C) h_i(n)`, même dans un coin. À sec strict aucune sortie n'est possible. Pour `0 < h_i <= h_sec` la vitesse est nulle mais une face HLL intérieure peut laisser sortir de l'eau sous l'effet de la différence de hauteur. À `C = 1` la borne est atteinte par une maille au repos entre quatre voisines sèches sur fond plat.

**Contrôle du pas.** Avant d'accepter le pas, vérifier le budget sortant avec les flux réellement appliqués. La somme `dt Σ max(f,0)/longueur`, où la longueur est `dx` ou `dy` selon la normale, doit tenir dans `h_i`. Vérifier également l'état obtenu après flux. Toute sortie d'une maille strictement sèche (`h_i = 0`), tout dépassement du budget, hauteur négative ou valeur non finie fait échouer le pas et le calcul, avec maille, flux et date du défaut. Aucune hauteur n'est écrêtée. En binaire64, l'écart à la limite `C = 1` peut être négatif de quelques unités d'arrondi **relativement à la hauteur initiale** (voir [les tirages](../../../validation/reports/gates/r0/schema-2d/relecture-fiches/resultats-2.txt)). La valeur par défaut `C = 0,9` garde une marge de 10 % en arithmétique exacte.

### 5.7. Propriétés et leur preuve

| Propriété | Énoncé | Preuve aujourd'hui | Cas qui la prouvera sur le moteur |
|---|---|---|---|
| Conservation du volume | La somme des `h` ne change que par les bords | Construction (un flux par face) | Conservation du volume |
| Équilibre au repos | Un lac au repos, îles comprises, reste au repos à l'arrondi près | `xia2017srm` ; calcul formel du contradicteur ; deux écritures indépendantes (écart de cote inférieur à 2e-15 m sur 1000 pas) | Lac au repos immergé, lac au repos avec île |
| Positivité | `h >= 0` pour les seuls flux admissibles, en nombres réels pour `C <= 1` | Section 5.6. Dérivation recoupée aux faces intérieures, prolongement aux bords proposé par le projet et [mis à l'épreuve](../../../validation/reports/gates/r0/schema-2d/bords-et-positivite/results.json) | Rupture sur fond sec, Thacker, robustesse |
| Force de pente sur un plan | La hauteur uniforme active et la vitesse normale de Manning sont un point fixe si les bords reconduisent cet état | Essais intérieurs de la décision 0010 et contrôle des deux extrémités en section 6 | Écoulement uniforme |
| Frottement sans inversion | Facteur entre 0 et 1 | Calcul formel | Mise au repos d'une lame mince |
| Ordre de précision | Ordre formel 1 sur solution lisse. Sur solution discontinue, l'ordre observé en norme L1 est inférieur à 1 ; pour un contact mobile (vitesse tangentielle) soumis à une diffusion numérique non nulle, l'ordre asymptotique attendu est 1/2 (`banks2008convergence`) | Oracle 1D du contradicteur, ruptures de barrage de 200 à 800 mailles : 0,65 à 0,84 sur la hauteur, 0,60 au plus bas sur le débit | Onde simple, convergence sur les solutions analytiques |

Ce que le schéma ne garantit pas : une inégalité d'entropie entièrement discrète (`audusse2004hydrostatic` en donne un contre-exemple pour sa propre reconstruction), la préservation d'un écoulement permanent avec débit, la symétrie bit à bit, la stabilité des vitesses dans une lame très mince. Le théorème de positivité porte sur la hauteur seulement. Voir les [limites](../limits.md).

## 6. Conditions aux limites

### 6.1. État de face et domaine admissible

`nu` est la normale sortante, `un` la vitesse selon `nu`, positive quand l'eau sort, et `ut` la composante tangentielle. Les indices `i` et `b` désignent la maille intérieure et la trace à la face. Un état actif a `h > h_sec`. Le régime est déterminé avec la vitesse **normale**. Un bord ouvert utilise le fond local `z_i`, donc `h_b = eta_b - z_i` pour un niveau en cote. Au mur, la maille miroir a le même fond et la même hauteur que la maille intérieure.

Le calcul par invariant suppose un écoulement régulier, une géométrie gelée et des sources négligées pour le transport sur la demi-maille. Il requiert **deux états actifs fluviaux**, `abs(un_i) < c_i` et `abs(un_b) < c_b`. Une onde acoustique sort de l'intérieur à `un_i + c_i > 0`, transportant `J = un_i + 2 c_i`. La seconde vient de l'extérieur. Vérifier l'intérieur avant le calcul de la trace et vérifier celle-ci avant tout flux.

| Type | Données et trace | Domaine et traitement |
|---|---|---|
| Mur | État miroir, `un_b = -un_i`, `ut_b = ut_i` | Tout régime, y compris sec. Flux numérique HLLC de la section 5.3, masse et flux tangentiel exactement nuls |
| Sortie libre | Copie de l'état intérieur, sans invariant | Prolongement constant. Adapté aux ondes toutes sortantes. Signaler le fluvial et le critique comme fermetures approchées. À sec strict, flux nul. Pour `0 < h_i <= h_sec`, pression seule |
| Niveau imposé | `h_b` donné ou déduit de la cote, `un_b = J - 2 c_b` | Deux états fluviaux, donc `c_b < J < 3 c_b`. Si `J < 2 c_b`, imposer `ut_b` depuis l'extérieur. Sinon reprendre `ut_i`, sans transport tangentiel à égalité |
| Débit entrant imposé | `q_b > 0` par unité de largeur et `ut_b` donnés. Résoudre `2 sqrt(g h_b) - q_b/h_b = J` et poser `un_b = -q_b/h_b` | Deux états fluviaux, en particulier `h_b > (q_b²/g)^(1/3)` |
| Entrée torrentielle | `h_b`, `q_b > 0` et `ut_b` donnés, `un_b = -q_b/h_b` | Deux états actifs, `un_i < -c_i` et `un_b < -c_b`. Toutes les ondes entrent, aucun invariant n'est emprunté à la maille |

Au débit imposé, le membre de gauche est strictement croissant de moins l'infini à plus l'infini. La racine unique est fluviale si et seulement si `J > sqrt(g h_crit)`, avec `h_crit = (q_b²/g)^(1/3)`. On peut alors l'encadrer entre `h_crit` et `J²/g`. Un état inactif, critique ou de régime incompatible à une face imposée, une donnée manquante ou une résolution en échec arrêtent le calcul **avant le pas**, avec la face, l'instant, les états concernés et la condition en défaut. Aucune commutation automatique. La transition de régime aux faces imposées et le démarrage d'une entrée sur lit sec restent hors de cette prescription.

À une sortie libre, la copie reste définie en cas de reflux. Elle reconduit aussi la vitesse tangentielle intérieure. Signaler dès le premier retour et publier le volume entré. C'est une hypothèse de prolongement uniforme, utile par exemple pour la décroissance homogène par frottement. Elle ne décrit pas une alimentation extérieure connue. Pour une entrée imposée, y compris un retour par un niveau imposé, la donnée tangentielle extérieure vaut zéro par défaut, choix visible et modifiable.

### 6.2. Flux et source de pente au bord ouvert

Affecter directement `f = -q_b` aux débits prescrits, y compris torrentiels. Refaire le produit `h_b un_b` peut perdre un bit. Pour les autres états ouverts, `f = h_b un_b`. Appliquer le flux physique de la trace, puis la correction de pente ci-dessous, dans le bilan sortant de la maille. Employer partout le même `f`. Un état fantôme traité par HLLC ne restituerait pas nécessairement le débit prescrit (voir [le témoin](../../../validation/reports/gates/r0/schema-2d/relecture-fiches/resultats.txt)).

```text
j = voisine de i vers l'intérieur, dans l'axe normal
d = z_i - z_j                         (0 sans voisine)
s = max(0, min(d, (h_i - h_j) + d))    (0 sans voisine)
F_sortant = (f, f un_b + g h_b²/2 + g h_i s, f ut_b)
```

Cette correction est une proposition du projet. Elle extrapole le relèvement de surface limité de la section 5.2 avec `db = 0` et utilise `h_i` pour le poids de la colonne. Elle n'affecte ni la masse ni le transport tangentiel. Multiplier la composante normale par `nu`, la tangentielle par le vecteur tangent, puis soustraire la contribution sortante. Il n'y a pas d'autre correction de fond à cette face.

- Au repos, une voisine mouillée donne `(h_i - h_j) + d = 0`. Si la voisine est sèche et la maille mouillée, `d <= 0`. Si la maille est sèche, `h_i s = 0`. La correction est donc nulle sur le lac, y compris au rivage. La trace doit respecter ce repos.
- Sur un plan et à hauteur uniforme active, `s = max(0,d)`. C'est exactement la correction vue de la maille sur une face intérieure prolongée de même pente, car `db = 0`, les deux traces valent `h_i` et `DbG = 0` dans le repère sortant. Si les traces ouvertes reproduisent l'état uniforme, la pente est donc rendue aussi aux extrémités d'une rangée d'au moins deux mailles. Avec `g h S = g n² q²/h^(7/3)` en écoulement longitudinal descendant de pente `S`, l'étape implicite de Manning ramène au débit initial, quel que soit le pas admissible.
- Sur un autre profil, cette fermeture unilatérale est une approximation. Les [essais de bord](../../../validation/reports/gates/r0/schema-2d/bords-et-positivite/essais.md) comparent la correction à son omission (perte de l'équilibre uniforme) et à une correction par la seule pente (perte du repos). Ils ne prouvent pas la stabilité des transitoires.

## 7. Diagnostics publiés avec chaque calcul

| Diagnostic | Définition | Ce qu'il dit |
|---|---|---|
| Bilan de volume | `R = V_fin - V_ini - V_entre + V_sorti` en m³. Donner aussi `abs(R) / max(V_ini, V_fin, V_entre, V_sorti)` si ce maximum est positif | Écart à la conservation avec les flux du calcul |
| Hauteur minimale | Plus petite hauteur rencontrée sur tout le calcul | Elle ne doit jamais être négative |
| Pas de temps | Minimum, médiane, nombre de pas | Un pas qui s'effondre signale une lame mince rapide ou une donnée de terrain douteuse |
| Rapport de marche `r` | Pour chaque maille mouillée, le maximum des valeurs absolues `abs(z_j - z_i)` sur les voisines de face, divisé par la hauteur d'eau ; carte du maximum dans le temps et part du volume concernée | Indicateur grossier des zones où le relief n'est pas résolu par rapport à la lame d'eau (limites S-3 et S-4). Deux faces de même `r` peuvent se comporter différemment selon la forme du fond |
| Nombre de Froude maximal | Par maille, avec la norme de la vitesse | Où l'écoulement a été torrentiel. Il ne suffit pas à annoncer un ressaut, qui dépend aussi de l'aval |

`V_ini` et `V_fin` sont les sommes des hauteurs multipliées par l'aire de maille aux deux extrémités de l'intervalle. `V_entre` et `V_sorti` cumulent respectivement `max(-f,0)` et `max(f,0)` sur chaque bord, multipliés par largeur de face et durée du pas. Si les quatre volumes sont nuls, donner seulement `abs(R)`. Pour suivre l'accumulation d'arrondi, publier le maximum depuis l'origine, le nombre de pas et l'échelle employée. En validation, appliquer la métrique et le seuil d'invariant fixés dans le cas (en enceinte fermée, échelle `V_ini` si positif). Hors cas étalonné, ne pas conclure automatiquement à partir d'un multiple de l'arrondi unitaire.

## 8. Paramètres et valeurs par défaut

Aucune valeur par défaut n'est cachée : chacune est visible, justifiée et modifiable ([PRODUCT.md](../../PRODUCT.md), constante 4).

| Paramètre | Valeur par défaut | Justification |
|---|---|---|
| Pesanteur `g` | 9,81 m/s² | Valeur des solutions analytiques de référence (`delestre2013swashes`) |
| Coefficient de Manning `n` | Aucune : l'utilisateur le fournit, par zone | Le frottement dépend du terrain ; une valeur unique par défaut serait une décision prise à la place de l'ingénieur. L'interface propose des valeurs de la littérature, avec leur source |
| Nombre de CFL | Fixé par la décision 0010 | Limite de positivité du schéma |
| Seuil de hauteur sèche | Fixé par la décision 0010 | Convention de calcul, étudiée par un cas de sensibilité |

Vérification : rédaction initiale par le fil science (Claude Fable), deux relectures de Codex (GPT-6) le 29 décembre 2026. La [deuxième relecture](../../../validation/reports/gates/r0/schema-2d/relecture-fiches/RELECTURE-FICHES-2.txt) a refusé la fermeture de bord. Codex a repris la preuve, les régimes et la pente, puis rejoué les témoins. Pour cette reprise, second fournisseur : non disponible (V4). Nouvel accord indépendant en attente. Domaine de validité non relu par un hydraulicien.
