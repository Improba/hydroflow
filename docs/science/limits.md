# Limites connues

Ce document dit ce que les modèles d'HydroFlow ne savent pas faire, ou font mal, et dans quelle mesure. Il est écrit **avant** le moteur (phase R0) : les limites ci-dessous viennent de la littérature, de la théorie du schéma et d'essais sur des prototypes indépendants du moteur. Chaque limite sera confrontée au moteur par un cas de la [matrice de validation](validation.md), et ce document sera corrigé à chaque porte de phase.

Trois règles de lecture. Une limite est **mesurée** quand un chiffre l'accompagne, avec le rapport qui le porte ; **démontrée** quand elle découle d'un raisonnement relu par le contradicteur ; **attendue** quand elle vient de la littérature sans essai du projet. Un résultat qui sort du domaine de validité reste calculé, mais il est signalé comme tel à l'écran et dans le dossier de calcul (lignes F-QUA-006 et F-QUA-007 de [PRODUCT.md](../PRODUCT.md)). Aucune limite n'est corrigée en silence par un réglage.

Les rapports cités sont sous `validation/reports/gates/r0/schema-2d/`. Les sources sont dans la [bibliographie](bibliography.md).

## 1. Limites du modèle physique

Elles tiennent aux hypothèses de la [fiche du modèle 2D](models/shallow-water-2d.md), sections 3 et 4, et aucun raffinement du maillage ne les lève.

| N° | Limite | Conséquence pour l'utilisateur | État |
|---|---|---|---|
| P-1 | Pression hydrostatique | Sur la crête d'un seuil, d'une digue ou d'un déversoir, la relation entre hauteur et débit est fausse ; un ressaut ondulé n'est pas représenté | Attendue |
| P-2 | Vitesse uniforme sur la hauteur, pas de turbulence horizontale | Les recirculations derrière un obstacle et les courants de coude sont qualitatifs | Attendue |
| P-3 | Pente modérée | Sur un versant à 30 %, l'erreur de principe est de l'ordre de 9 % | Attendue (ordre de grandeur non relu à une source) |
| P-4 | Fond fixe, frottement de Manning constant | Une brèche qui s'élargit, un lit qui s'érode, une végétation qui se couche ne sont pas calculés | Attendue |
| P-5 | Une seule cote de surface par point | Pas d'écoulement en charge sous un pont ou dans une buse | Attendue |
| P-6 | Front d'une onde sur fond sec | Sans frottement, le front théorique avance trop vite ; avec frottement, sa vitesse dépend du coefficient de Manning choisi près du front, où la loi de Manning est elle-même en défaut | Attendue |

## 2. Limites du schéma numérique

| N° | Limite | Mesure ou énoncé | État |
|---|---|---|---|
| S-1 | **Ordre 1 : fronts et ondes étalés.** L'erreur diminue lentement quand le maillage s'affine | Ruptures de barrage sur fond plat, de 200 à 800 mailles : ordre observé de 0,65 à 0,85 en norme L1 (`oracle-1d/journal.txt`). Sur une discontinuité de vitesse tangentielle, l'ordre attendu est 1/2 (`banks2008convergence`) | Mesurée sur prototype |
| S-2 | **Front sec : une pellicule d'eau devance le front.** À chaque pas, le schéma mouille une maille de plus avec une hauteur infime | Rupture sur fond sec, 800 mailles sur 10 m : le bord mouillé est à 9,95 m quand le front exact est à 7,66 m ; la ligne de hauteur 0,5 micromètre est en retard de 0,31 m, soit 12 % du chemin parcouru (`oracle-1d/ritter.json`). L'étendue en eau et les temps d'arrivée se lisent donc toujours avec un seuil de hauteur affiché | Mesurée sur prototype |
| S-3 | **Fond rugueux plus fin que la maille : débit surestimé.** Un relief en dents de scie d'une période de quelques mailles n'est pas résolu | Pente moyenne de 5 %, dents de 0,5 puis 2 fois la hauteur d'eau, période de 4 mailles : débit 1,6 puis 7,4 fois celui d'une grille seize fois plus fine, pour les trois reconstructions essayées (`depart-reconstruction/DEPARTAGE.md`, essai T6) | Mesurée sur prototype |
| S-4 | **Force de pente sur un fond qui n'est pas plan.** La reconstruction retenue rend la force de pente exacte sur un plan incliné. Aux cassures et aux extrema du fond, elle revient à une reconstruction hydrostatique, qui ne capte que la fraction `1 - r/2` de cette force (`r` : marche de fond par maille divisée par la hauteur d'eau) | Sur un plan : vitesse d'un écoulement uniforme exacte de `r = 0,05` à `r = 20` (deux écritures indépendantes). Avec la reconstruction d'Audusse et al., qui sert de témoin : vitesse sous-estimée de 5 % à `r = 0,2`, de 29 % à `r = 1`, de 78 % à `r = 10` (`chen2017reconstruction` ; `essais-du-fil-science/uniforme_frottement.txt`). Le diagnostic `r` publié avec chaque calcul montre où la limite joue | Démontrée et mesurée sur prototype |
| S-5 | **Écoulement permanent avec débit : le débit calculé n'est pas uniforme.** Le schéma n'est équilibré qu'au repos | Bosse en régime fluvial : écart maximal de débit de 0,6 % à 200 mailles et de 0,3 % à 400 ; au droit d'un ressaut, l'écart local reste de l'ordre de 25 % du débit quelle que soit la grille (`depart-reconstruction/DEPARTAGE.md`, essai T5) | Mesurée sur prototype |
| S-6 | **Position d'un ressaut** | À une fraction de maille près : 1 à 3 cm pour des mailles de 6 à 12 cm ; la reconstruction retenue place le ressaut 2,7 cm trop loin, contre 1,1 cm pour le témoin (essai T5) | Mesurée sur prototype |
| S-7 | **Oscillations de la reconstruction de surface près d'un rivage mobile** | Cuve parabolique sans frottement : la variation totale de la cote dépasse celle du témoin à certains instants, alors que l'erreur L1 après cinq périodes est 6,5 fois plus faible (essai T8). Signalé dans la littérature (commentaire et réponse cités à l'entrée `xia2017srm`) | Mesurée sur prototype |
| S-8 | **Lames très minces.** Sous le seuil de hauteur sèche, le débit est mis à zéro : c'est une convention, pas une physique | Sans seuil, deux reconstructions sur trois s'arrêtent sur un débit non nul dans une maille sèche (essai T8, variante en sec strict). L'effet du seuil sur les résultats est mesuré par un cas de sensibilité | Mesurée sur prototype |
| S-9 | **Pas de temps à la limite de positivité.** La hauteur reste positive si `dt (ax/dx + ay/dy) <= 1`, et cette borne est atteinte | Une maille au repos entourée de mailles sèches perd toute son eau en un pas à la limite. Si les flux employaient les vitesses de lit sec `u ± 2c` avec un pas calculé aux centres, la hauteur deviendrait négative d'un tiers (`relecture-equations/RELECTURE.md`, énoncés D1c et D1d) : c'est pourquoi le schéma ne les emploie pas | Démontrée |
| S-10 | **Pas d'inégalité d'entropie entièrement discrète** | La littérature en donne un contre-exemple pour la reconstruction hydrostatique (`audusse2004hydrostatic`, section 2.2) et constate qu'aucune instabilité n'apparaît en pratique tant que la hauteur reste positive | Attendue |
| S-11 | **Grille uniforme.** Bords en escalier ; un mur, une digue ou un fossé plus étroit qu'une maille n'existe que si le terrain fourni le porte | Sans mesure | Attendue |
| S-12 | **Symétrie à l'arrondi près, pas bit à bit** | Un problème transposé en x et y donne le résultat transposé à 1e-15 près (`essais-du-fil-science/controle-note-provisoire.txt`) | Mesurée sur prototype |

## 3. Ce qui n'est pas encore connu

| Sujet | Pourquoi c'est ouvert | Quand |
|---|---|---|
| Positivité, stabilité et symétrie du schéma complet en 2D, avec le flux HLLC | Les essais de la phase R0 sont en 1D, sauf le contrôle de positivité du flux de masse | Phase D1, cas non négociables |
| Écart entre simple et double précision | Les codes rapides sur carte graphique calculent en simple précision ; un essai publié trouve la même hauteur sur 99,3 % des mailles mouillées et 5 mm d'écart au plus (`rehman2026lisflood83`), sur un autre schéma | Essai borné avant la phase D5 (point ouvert O9) |
| Gain d'un schéma d'ordre 2 | Il réduirait S-1, S-2 et S-5 ; son coût et son gain ne sont pas mesurés | Phase D1, essai erreur contre coût (point ouvert O8) |
| Comportement sur un relief réel au pas des données | S-3 et S-4 dépendent de la rugosité du terrain à l'échelle de la maille | Phase D2, premier calcul sur terrain réel, avec la carte du diagnostic `r` |
| Sensibilité au seuil de hauteur sèche | La valeur par défaut est une convention | Phase D1, cas de sensibilité |

## 4. Échecs conservés

Un échec significatif n'est jamais effacé : il est décrit ici, avec le rapport qui le porte.

| Date | Objet | Échec | Suite |
|---|---|---|---|
| 29 décembre 2026 | Reconstruction de Chen et Noelle, candidate du schéma | Sur une lame mince à 21 % de pente, son erreur augmente quand le maillage s'affine de 50 à 400 mailles (essai T3) | Candidate écartée ; le résultat reste dans `depart-reconstruction/` |
| 29 décembre 2026 | Qualification du premier code tiers de référence | Voir la décision d'architecture sur le code tiers : valeurs publiées non reproduites | Décrit dans la décision et dans le rapport de qualification |

Vérification : écrit par le fil science (Claude Fable) le 29 décembre 2026 d'après les essais du contradicteur (Codex, gpt-6.2-sol) et les siens ; chiffres recopiés des rapports cités ; non relu par un hydraulicien. La relecture de ce texte par le contradicteur reste à faire.
