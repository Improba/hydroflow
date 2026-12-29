# Fiche de modèle : Saint-Venant 1D et emboîtement à sens unique

| Élément | Valeur |
|---|---|
| Modèle | Écoulement à surface libre le long d'un bief, une dimension, sections en travers quelconques, pression hydrostatique |
| Lignes du produit | F-1D-001 et F-1D-002 ([PRODUCT.md](../../PRODUCT.md), section 4.3). Hors de cette fiche : F-1D-003 (réseau avec confluences, non placée), F-1D-004 et F-1D-005 (écartées, section 5) |
| Phase | Développement en D3, après le 2D et le passage sur carte graphique ([plan D3](../../plans/d3.md)) |
| Schéma numérique | Ouvert : orientation en section 5, fixé à l'entrée de D3 (lot D3-1) |
| État | Écrite en R0, avant tout code du 1D. Rien n'est calculé : ce qui suit est ce que le moteur devra prouver |
| Fiche sœur | [Saint-Venant 2D](shallow-water-2d.md) ; [limites](../limits.md), [matrice de validation](../validation.md), [protocole](../protocol.md) |

Cette fiche fixe ce que le modèle 1D calculera, ce qu'il suppose, où il est valide et, surtout, à quelles conditions l'emboîtement à sens unique entre un bief 1D et une zone 2D coïncide avec un couplage dans les deux sens. Les sources qui ne sont pas encore dans la [bibliographie](../bibliography.md) sont citées en entier avec leur statut ; elles sont listées en section 9.

## 1. Ce que le modèle calcule

Le long de l'axe d'un bief et à chaque instant : la **cote de la surface libre**, supposée la même sur toute la largeur de la section, et le **débit** qui traverse la section. Il en déduit la hauteur au point bas, l'aire mouillée, la vitesse moyenne de la section, le nombre de Froude, les maxima et les instants d'arrivée.

Il ne calcule pas ce qui varie dans la section : ni répartition des vitesses entre le lit et les berges, ni pente transversale de la surface, ni débordement vers une plaine. Il ne calcule pas non plus un réseau de biefs, un ouvrage, un écoulement en charge.

## 2. Équations

Inconnues : l'aire mouillée `A` (m²) et le débit `Q` (m³/s). Données de chaque section, en fonction de la hauteur `zeta` (m) comptée au-dessus du point bas `zb(x)` (m) : la largeur `sigma(x, zeta)` (m), d'où l'aire et la largeur au miroir `B = sigma(x, h)` (m), où `h` est la hauteur au point bas ; et le périmètre mouillé `P` (m), qui vient du profil levé complet ou d'une table séparée, parce que la largeur seule ne donne pas la longueur des deux berges. La cote de la surface est `eta = zb + h`. Forme conservative dite de Cunge et Liggett (Hodges 2019, éq. 4 à 7 ; Morales-Hernández et al. 2016, éq. 1 à 6 ; sources consultées) :

```text
d(A)/dt + d(Q)/dx = 0
d(Q)/dt + d(Q²/A + g I1)/dx = g I2 + g A (S0 - Sf)

I1 = intégrale de 0 à h de (h - zeta) sigma(x, zeta) d(zeta)          (m³)
I2 = intégrale de 0 à h de (h - zeta) d(sigma)/dx (x, zeta) d(zeta)   (m², dérivée à zeta fixé)
S0 = - d(zb)/dx      Sf = n² Q |Q| / (A² R^(4/3))      R = A / P
```

`g I1` est la poussée hydrostatique sur la section divisée par la masse volumique (m⁴/s²) ; `g I2` est la réaction des berges qui s'élargissent ou se resserrent (m³/s²) ; `g A S0` est le poids projeté sur l'axe ; `g A Sf` est le frottement de Manning, `n` en s/m^(1/3), `R` le rayon hydraulique (m). Chaque terme de la seconde équation est en m³/s². Le coefficient de quantité de mouvement de Boussinesq, que Hodges écrit `beta` devant `Q²/A`, vaut 1 ici (hypothèse H3).

Variantes de convention, à ne pas mélanger. (1) Si la largeur est tabulée en cote absolue `z` et non en hauteur `zeta`, la dérivée de `I2` est prise à `z` fixé et la partie géométrique du second membre devient `g I2 - g sigma_b h d(zb)/dx`, avec `sigma_b` la largeur au point bas ; le frottement `- g A Sf` reste (Balbás et Hernández-Dueñas, éq. 1 et 2, source consultée, où `g` est inclus dans `I1` et `I2`). L'équivalence des deux conventions se vérifie par dérivation sous l'intégrale ; le contradicteur l'a contrôlée par calcul formel. (2) `R = A / B` est la profondeur hydraulique, une fermeture distincte du rayon hydraulique ; Morales-Hernández et al. 2016 la prennent pour donner à `n` le même sens en 1D et en 2D (source consultée).

Forme équivalente en cote de surface. La dérivation sous l'intégrale donne `d(I1)/dx = A d(h)/dx + I2` (contrôlée par calcul formel par le contradicteur). La seconde équation s'écrit donc aussi `d(Q)/dt + d(Q²/A)/dx = - g A d(eta)/dx - g A Sf` (Hodges 2019, éq. 3, source consultée). Au repos (`Q = 0`), la forme de Cunge et Liggett exige l'identité `d(I1)/dx = I2 + A S0` à toute cote ; en géométrie lisse, elle équivaut à `eta` constant là où `A > 0` (Hodges 2019, éq. 12 et 13). Une rive sèche ou une discontinuité de section demandent un traitement numérique propre. **La forme en cote de surface est la plus sûre pour l'équilibre au repos** : son terme source s'annule dès que `eta` est uniforme, alors que la forme de Cunge et Liggett ne reste au repos que si la discrétisation de `I1`, `I2` et `S0` respecte l'identité à toute cote. Elle a deux défauts : toute la pression passe dans le produit non conservatif `A d(eta)/dx`, qui demande une discrétisation compatible avec les sauts, et le 1D rectangulaire ne s'y écrit plus sous la forme de flux du 2D. Le choix est ouvert (section 5).

Célérité des ondes : `c = sqrt(g A / B)`. Nombre de Froude : `Fr = |Q| / (A c)`. Pour `A > 0` et `B > 0`, les vitesses caractéristiques sont `u - c` et `u + c`, avec `u = Q / A` (Balbás et Hernández-Dueñas, éq. 3 et 4 ; Morales-Hernández et al. 2016, éq. 40). La section est critique quand `Fr = 1`, soit `Q² B = g A³`.

**Cas rectangulaire de largeur constante.** Avec `sigma = b` constant : `A = b h`, `I1 = b h²/2`, `I2 = 0`. Si `R = h` (périmètre réduit au fond, ou profondeur hydraulique `A / B`), la division par `b` donne, avec `q = Q / b` :

```text
d(h)/dt + d(q)/dx = 0
d(q)/dt + d(q²/h + g h²/2)/dx = - g h dz/dx - g n² q |q| / h^(7/3)
```

Au continu, ce sont exactement les équations de la [fiche 2D](shallow-water-2d.md) pour `qy = 0` et un écoulement sans variation selon `y`. Avec le périmètre complet `P = b + 2h`, l'identité tombe : pour `b = 2h`, `R = h/2` et le frottement vaut `2^(4/3)`, soit environ 2,52 fois celui du 2D. C'est le contrôle croisé prévu (cas « 1D contre 2D » du [plan D3](../../plans/d3.md)) : un canal rectangulaire calculé en 1D doit redonner, à l'arrondi près, le 2D sur une rangée de mailles bordée de murs. L'identité **numérique** exige en plus la même reconstruction, le même flux, le même traitement du sec, des bords compatibles, le même pas de temps et le même ordre de mise à jour. La règle de pas du 2D, `dt = C / (ax/dx + ay/dy)` (fiche 2D, section 5.6), compte la célérité dans les deux directions même sur une rangée sans flux latéral : à `h = 1 m`, eau immobile et `dx = dy = 1 m`, le pas 2D est moitié du pas 1D. Le cas de contrôle croisé impose donc au 1D le pas du calcul 2D en bande.

## 3. Hypothèses

| N° | Hypothèse | Ce qu'elle écarte |
|---|---|---|
| H1 | Eau incompressible de masse volumique constante ; pression hydrostatique | Comme H1 et H2 de la fiche 2D |
| H2 | Écoulement unidirectionnel le long d'un axe ; pente de l'axe modérée | Méandres serrés, courants transversaux, recirculations |
| H3 | Vitesse uniforme dans la section (coefficient de Boussinesq égal à 1) | Lit composé où le lit mineur va plus vite que les berges |
| H4 | Surface horizontale dans la section | Dévers dans un coude, débordement d'un seul côté |
| H5 | Sections décrites par la largeur en fonction de la cote et par le périmètre mouillé (profil complet ou table séparée), interpolées entre sections | Géométrie entre deux sections levées autre que celle que l'interpolation suppose |
| H6 | Un seul bief, sans confluence ni défluence | Réseau (F-1D-003, non placée) |
| H7 | Aucun ouvrage : ni seuil, ni vanne, ni pont | Pertes de charge singulières |
| H8 | Pas de lit composé ni de casier : une seule section d'écoulement, tout le volume est actif | Zones de stockage, échange entre lit mineur et lit majeur |
| H9 | Surface libre partout : pas de régime en charge | Buse, pont noyé, galerie |
| H10 | Fond fixe et imperméable, frottement de Manning à coefficient constant, aucun apport latéral | Érosion, infiltration, pluie, affluent ponctuel |

## 4. Domaine de validité

| Situation | Validité | Pourquoi |
|---|---|---|
| Crue dans un lit unique, bien contenu, sections levées assez serrées | Valide | Toutes les hypothèses tiennent |
| Canal artificiel prismatique | Valide | H4 et H5 sont exactes |
| Rivière qui déborde en lit majeur | Hors validité dès le débordement | H3, H4 et H8 : la plaine relève du 2D ou d'un emboîtement |
| Méandre serré, confluence | Qualitatif ou hors validité | H2, H4, H6 |
| Seuil, pont, vanne | Hors validité sur l'ouvrage | H1 et H7 ; une loi d'ouvrage n'est pas prévue en D3 |
| Ressaut, onde de rupture dans le lit, loin d'un changement brusque de section | Hauteurs conjuguées et célérité valides si les bilans de masse et de quantité de mouvement sont respectés ; forme interne non résolue | Relations de saut du modèle |
| Ressaut sur un changement brusque de section | Position douteuse | Elle dépend aussi du traitement des termes sources |
| Sections espacées de plus que la longueur des variations du lit | Douteux | H5 : le volume et le terme `I2` dépendent de l'interpolation |

## 5. Schéma numérique : orientation, ouverte

Orientation, fixée à l'entrée de D3 (lot D3-1), dans la famille retenue pour le 2D par la [décision d'architecture 0010](../../architecture/adr/0010-schema-2d.md) : volumes finis explicites, même flux numérique que le 2D, appliqué entre sections. Le but est que le 1D rectangulaire de la section 2 reproduise le 2D sur une rangée à l'arrondi près, aux conditions de la section 2 ; un schéma implicite est hors de D3.

Difficulté connue : l'équilibre au repos en canal non prismatique (Hodges 2019, section 3.3, source consultée). Options publiées, aucune n'est retenue ici :

| Option | Principe | Statut de la source |
|---|---|---|
| Remplacer `I2 + A S0` par la différence de `I1` à surface horizontale | Repos exact si la pression est calculée de la même façon au flux et à la source et si le sec est traité de façon cohérente (Schippa et Pavan 2008, rapporté par Hodges 2019) | Relevé indirect |
| Reformuler en cote de surface et aire totale, géométrie linéaire par morceaux | Schéma central prouvé bien équilibré et positif, sec et mouillé traités (Balbás et Hernández-Dueñas, éq. 12, section 2.2) | Source consultée |
| Formes de volumes finis en pression piézométrique, sans `S0` | Hodges 2019, sections 4 et 5 | Source consultée |
| Traitement décentré des termes sources en géométrie irrégulière | Vázquez-Cendón 1999, J. Comput. Phys. | Relevé indirect |
| Reconstruction hydrostatique étendue aux sections quelconques | Généralisation de `audusse2004hydrostatic` | Hypothèse : aucune source ouverte ne l'établit pour une section quelconque |

## 6. Conditions aux limites

Le long de `dx/dt = u ± c`, on a `du ± (g/c) dh = [g (S0 - Sf) ∓ (u c / A) d(A)/dx à h fixé] dt` (signe confirmé par le contradicteur, par projection sur les vecteurs propres à gauche). Sur la dernière demi-maille, la géométrie est gelée et le second membre négligé, comme dans la fiche 2D : on emploie alors `u ± Phi(h)`, avec `Phi(h) = intégrale de 0 à h de sqrt(g B / A) d(zeta)`, calculée sur **une même section de référence** pour `Phi(h_i)` et `Phi(h_b)`. Ce n'est un invariant qu'à géométrie gelée ; à géométrie variable, la dérivée totale de `u ± Phi(x, h)` ajoute `± (u ± c) d(Phi)/dx à h fixé` au second membre. En section rectangulaire, `Phi(h) = 2 sqrt(g h)`.

**Les états de bord sont des états de face.** Le flux physique de l'état de bord est appliqué directement à la face du bord ; l'état n'est pas une maille fantôme passée dans le flux numérique. Le contradicteur montre en 2D qu'une maille fantôme au débit imposé de 1 m²/s, avec `h_i = 1 m` et eau immobile, injecte 1,065 m²/s avec HLLC, soit 6,5 % de trop. Avec un état de face, le flux de masse au bord vaut exactement `Q_b`. Comme en 2D, affecter le débit signé prescrit directement au flux de masse. Les sources géométriques de bord restent à discrétiser. Dans le contrôle rectangulaire elles doivent reproduire la correction de pente de la section 6.2 de la fiche 2D. Un calcul par invariant suppose un intérieur et une trace fluviaux actifs.

| Bord | Grandeur imposée | État de face | Condition |
|---|---|---|---|
| Amont | Débit `Q_b > 0` | `h_b` racine de `Q_b / A(h_b) - Phi(h_b) = u_i - Phi(h_i)`, puis `u_b = Q_b / A(h_b)` | Racine sur la branche fluviale |
| Amont | Débit et cote | Les deux imposés | Régime torrentiel entrant |
| Aval | Cote `eta_b`, d'où `h_b > 0` | `u_b = u_i + Phi(h_i) - Phi(h_b)` | Régime fluvial au bord |
| Aval | Loi de tarage `Q = T(eta)` | `h_b` racine de `T(zb + h_b) / A(h_b) + Phi(h_b) = u_i + Phi(h_i)` | Racine sur la branche fluviale |
| Aval | Aucune | État de face égal à l'état intérieur | Fermeture numérique pour deux familles sortantes, régime torrentiel sortant |

Au débit amont, la dérivée de `h -> Q_b / A(h) - Phi(h)` vaut `- Q_b B / A² - g / c < 0`, et la fonction tend vers plus l'infini quand `A` tend vers zéro : la racine est unique si elle existe. Elle doit appartenir à l'image de la branche fluviale de la section tabulée, avec `A > 0` et `B > 0` ; sinon le moteur signale une donnée insuffisante. Pour la loi de tarage, la dérivée de `T / A + Phi` vaut `T' / A + (B / A) (c - u)` : si `T' >= 0`, elle est positive sur tout intervalle régulier où `u < c`. Avec une loi continue, cela donne au plus une racine **par branche fluviale connexe**, y compris par morceaux si la fonction reste continue et croissante à chaque raccord.

Le [contre-exemple du contradicteur](../../../validation/reports/gates/r0/schema-2d/relecture-fiches/resultats-2.txt) emploie `g = 1` et une largeur qui passe de 1 à 100 à `h = 1`. Avec `T = 0,5` constant, `T/A + Phi` vaut `0,5/h + 2 sqrt(h)` au-dessous, puis `0,5/A + 1,8 + 0,2 sqrt(A)` au-dessus, avec `A = 1 + 100(h - 1)`. L'invariant 2,45 donne deux racines fluviales séparées par une zone non fluviale. Cette géométrie sert à tester le raisonnement indépendamment des restrictions H3 et H8 de D3. Découper la table aux ruptures et points critiques, vérifier séparément les raccords et encadrer la racine sur chaque composante admissible. Si plusieurs solutions subsistent sans branche expressément choisie, arrêter sur une ambiguïté. Si aucune n'existe, rejeter la condition. Pour une loi décroissante, l'unicité tombe : en unités où `g = b = 1`, `T(1) = 0,4` et `T(1,21) = 0,242` donnent le même invariant 2,4, avec `Fr = 0,4` et `0,182` (contre-exemple du contradicteur). Dans tous les cas, le régime de la racine est contrôlé après calcul et une racine non fluviale est signalée. Le retour d'eau à un bord d'entrée, la transition critique au bord et le lit sec au bord sont des branches explicites, ouvertes, à écrire en D3.

## 7. Emboîtement à sens unique

Deux modèles se suivent dans le sens de l'alimentation : le modèle amont (1D ou 2D) est calculé d'abord, sans rien savoir du modèle aval, et l'histoire de son bord sert de condition d'entrée au modèle aval (2D ou 1D). C'est la ligne F-1D-002. L'interface est frontale en D3 : l'extrémité d'un bief contre une ligne de mailles. L'interface latérale (déversement par-dessus les berges) n'est pas couverte par cette fiche.

**Raisonnement par les caractéristiques.** En régime fluvial à l'interface, une caractéristique (`u + c`) entre dans le modèle aval et une autre (`u - c`) en sort pour remonter vers le modèle amont. Pour la partie acoustique, le modèle aval accepte donc une seule donnée à son bord d'entrée. Imposer deux valeurs arbitraires, cote et débit, surdétermine le problème ; des valeurs compatibles avec la caractéristique sortante pourraient coïncider des deux côtés, mais le modèle amont, calculé seul, n'a aucun moyen de les connaître. Si l'on n'impose que le débit, la cote à l'interface est fixée par le modèle aval ; le modèle amont, lui, a calculé sa propre cote avec la condition aval qu'il a fallu lui donner (cote, loi de tarage ou sortie libre, choisie par l'utilisateur). Les deux cotes peuvent différer, et le remous de l'aval n'atteint pas l'amont : c'est l'erreur de modèle de l'emboîtement. En régime torrentiel dans le sens de l'alimentation, les deux caractéristiques acoustiques entrent dans le modèle aval, qui reçoit ses deux données du modèle amont, et celui-ci n'en demande aucune à ce bord. Côté 2D, il s'y ajoute le mode tangentiel, advecté à la vitesse normale : une entrée 2D demande deux données en fluvial et trois en torrentiel. Imposer un écoulement normal à la ligne est un choix de modèle qui ferme ce mode.

Ce raisonnement donne un critère **local** de causalité, en écoulement régulier. Il ne suffit pas à garantir l'exactitude globale : une perturbation finie peut remonter. Témoin du contradicteur : avec `h = 1 m` et `u = 8 m/s` à l'amont (`Fr` voisin de 2,55) contre `h = 4 m` et `u = 0,572 m/s` à l'aval, les relations de Rankine-Hugoniot donnent un ressaut qui remonte à 1,905 m/s, dans un amont pourtant torrentiel.

**Condition de validité.** On ne retient l'hypothèse d'une alimentation indépendante de l'aval que si les quatre conditions suivantes tiennent pendant tout le calcul :

1. sur **toute** face mouillée de l'interface et à tout instant, `un - c > m c` dans le sens de l'alimentation, `un` étant la vitesse normale et `m >= 0` une marge ouverte ;
2. aucun ressaut ni remous ne remonte jusqu'à l'interface ;
3. les traces décrivent la même cote, section mouillée, répartition de vitesse et les mêmes flux intégrés après projection (points b et c) ;
4. la direction tangentielle est fermée par un choix déclaré : en D3, écoulement normal à la ligne.

Une section de contrôle critique (`Q² B = g A³`) est un candidat si elle est représentée, dénoyée pendant tout le calcul et si l'interface se trouve **en aval** sur la branche torrentielle. La section critique elle-même ne satisfait pas le test strict. En D3 un resserrement progressif peut convenir. Un seuil construit ou une chute avec décollement de nappe sortent des hypothèses H1 et H7. Déclarer une section de contrôle ne démontre ni sa présence ni son indépendance de l'aval.

**(a) Contrôle dans le temps.** Former les intervalles communs en coupant chaque pas aval à **chaque** changement de trace de l'historique amont et à chaque changement d'état aval utilisé par le schéma. Contrôler les deux côtés face par face sur chaque intervalle non vide, y compris les limites gauche et droite aux changements d'état. Pour des traces constantes par morceaux, une évaluation par morceau suffit. En cas d'interpolation, borner sur le morceau ou le subdiviser aux franchissements des critères. Un intervalle sans borne fiable, une trace manquante ou un état sec d'un seul côté laisse la compatibilité non établie. Ces tests portent sur l'historique discret. Ils ne permettent pas d'exclure une onde entre deux observations physiques. Une moyenne peut masquer une face fluviale : deux faces de même largeur avec `h = 1 m`, à 1 et 7 m/s, ont des Froude de 0,319 et 2,235, de moyenne 1,277 (témoin du contradicteur).

| Grandeur | Définition | Verdict |
|---|---|---|
| Causalité par face | `un - c` sur chaque face mouillée côté 2D, et à la section d'interface côté 1D | Violé dès qu'une face a `un - c <= m c` ; marge `m` ouverte |
| Sens de l'écoulement | Signe du débit normal de chaque face, positif dans le sens de l'alimentation | Violé dès qu'une face rend de l'eau |
| Remontée d'un ressaut | Changement de régime détecté dans les mailles voisines de l'interface, côté aval | Violé ; méthode de détection ouverte |
| Section de contrôle | Présente dans la géométrie amont ; état critique retrouvé dans le calcul amont ; non-noyage contrôlé par la cote aval | Critère de noyage ouvert |
| Écart de cote | Différence entre les cotes des mailles adjacentes des deux côtés, série dans le temps | Diagnostic publié dans tous les cas ; une cote commune imposée à la trace ne l'annule pas |
| Durée de violation | Durée cumulée, plus longue période continue, part du volume transféré pendant la violation | Publiées ; seuil de tolérance ouvert |

**(b) Bilan du transfert : un invariant à faire respecter.** Le modèle aval reçoit comme flux de masse entrant le volume réellement sorti du modèle amont, calculé par le flux numérique amont et pondéré par le recouvrement exact des intervalles de temps des deux modèles. Il ne reçoit pas un débit instantané échantillonné, ni un état fantôme au débit imposé, qui ne garantit pas la conservation (section 6). `V_amont` est le volume sorti par le bord amont, `V_aval` le volume entré par les faces de l'interface. L'écart doit rester à l'arrondi près, en relatif à `V_amont`, avec un seuil absolu quand `V_amont` est nul : c'est l'invariant exact du cas « bilan d'interface ».

**Référence pour l'équivalence discrète.** Comparer conceptuellement au même couple 1D et 2D avec échange réciproque, mêmes états initiaux, grilles, projection de section, sous-pas, loi de flux, discrétisation des sources et ordre des opérations. Ce comparateur définit une propriété mathématique, sans proposer une fonction de couplage réciproque dans le produit. Pour obtenir les mêmes mises à jour par récurrence, il faut vérifier que le flux amont de cette référence est indépendant de l'état aval rencontré et que chaque bilan de maille reçoit les mêmes contributions sur chaque sous-pas. Cela inclut la masse, les composantes de quantité de mouvement avec pression, les sources de raccord et le mode tangentiel. La seule vérification du Froude ne démontre pas cette identité pour un flux numérique.

Sur chaque recouvrement, intégrer le **flux** en le multipliant par la durée commune et la largeur de face. Une éventuelle conversion au pas aval porte sur ces intégrales. Pour `h = 1 m`, deux demi-intervalles à `q = 4` puis `8 m²/s` transportent le même volume que `q = 6 m²/s` constant. Pourtant la moyenne de `q²/h + g h²/2` excède la valeur au débit moyen de `(8 - 4)²/(4 h)`. L'[essai de transfert](../../../validation/reports/gates/r0/schema-2d/bords-et-positivite/results.json) teste cet écart et un épisode fluvial masqué entre deux états torrentiels.

Le calcul **tout 2D** du [plan D3](../../plans/d3.md) mesure un autre écart, celui des modèles et du raccord réunis. Publier cet écart, les résidus de flux de quantité de mouvement et les violations détectées. Si les tests échouent, signaler la perte de validité sans changer de modèle. Une violation, même brève, interdit de revendiquer l'équivalence, quel que soit le seuil pratique d'alerte retenu.

**(c) D'une section 1D à une ligne de mailles 2D.** Le débit `Q` d'une section est réparti sur les faces mouillées de la ligne par des poids normalisés tenant compte des largeurs de face, ce qui garantit une somme égale à `Q`. Options, non tranchées : débit unitaire uniforme sur la largeur mouillée ; débit unitaire proportionnel à `h`, soit une vitesse uniforme ; débit unitaire proportionnel à `h^(5/3)`, répartition d'un écoulement normal de Manning à `n`, pente d'énergie et `R = h` communs (contrôlé par le contradicteur). En sens inverse, du 2D vers le 1D, `Q` est la somme des flux normaux intégrés sur les largeurs de face, et la cote transmise, si elle est requise, est une moyenne dont la pondération est ouverte. Que la section 1D et la ligne 2D décrivent la même relation entre cote et aire améliore le volume et les états d'interface. Une incompatibilité ne fait pas à elle seule bouger un lac au repos si les deux côtés partagent la cote et voient un flux nul ; le cas « repos d'interface » le vérifie.

**État de l'art et prix du sens unique.** Tous les couplages 1D-2D relevés sont dans les deux sens (relevé de l'état de l'art du projet, section 3). Morales-Hernández et al. 2016 construisent deux stratégies, conservation de la masse seule et conservation de la masse et de la quantité de mouvement. Ils choisissent l'une ou l'autre par un Froude moyen sur la zone de couplage (éq. 40). La première impose une cote commune dans la zone de couplage, en répartissant le volume total de la zone entre les deux modèles par des tables cote-volume (éq. 27), dans les configurations frontale et latérale de leur article (source consultée). Cela ne garantit rien pour une interface où le régime varie d'une face à l'autre. Aucune publication trouvée ne fait du sens unique un objet d'étude avec un contrôle de validité publié. Le prix du sens unique est connu : un remous aval éventuel n'atteint pas l'amont. Le cas tout 2D mesure l'écart d'ensemble. Sa contrepartie : deux calculs indépendants, un bilan exact et simple à prouver, un calcul amont réutilisable pour plusieurs calculs aval. Le couplage dans les deux sens reste écarté (F-1D-004) ; cette fiche ne le rouvre pas.

## 8. Ce qui est ouvert

| Sujet | Fixé quand |
|---|---|
| Schéma : flux, reconstruction, forme des équations discrétisées (Cunge et Liggett ou cote de surface), traitement du sec, des rives et des discontinuités de section | Entrée de D3, lot D3-1, dans la famille de la décision 0010 |
| Fermeture du frottement dans le cas général (rayon hydraulique `A / P` ou profondeur hydraulique `A / B`) et source du périmètre | Entrée de D3, lot D3-1 |
| Interpolation de la géométrie entre sections levées | Entrée de D3, lot D3-1 |
| Branches de bord : retour d'eau, transition critique, lit sec ; existence de la racine pour une loi de tarage | Entrée de D3, lot D3-1, relu par le contradicteur |
| Marge `m`, détection d'un ressaut qui remonte, seuil de durée de violation, critère de noyage | Entrée de D3, lot D3-2, avant le premier code du couplage |
| Grandeur transmise en régime fluvial (débit pressenti, parce qu'il garde le bilan exact) | Entrée de D3, lot D3-2 |
| Répartition du débit sur la ligne de mailles, moyenne de cote du 2D vers le 1D, seuil absolu du bilan | Entrée de D3, lot D3-2 |
| Interface latérale | À l'affermissement du plan D3 (section 11 du plan) |
| Seuils des dix cas et critère de bénéfice | Entrée de D3, lot D3-2 |

## 9. Sources citées hors de la bibliographie

| Référence | Statut |
|---|---|
| Hodges B. R., « Conservative finite-volume forms of the Saint-Venant equations for hydrology and urban drainage », Hydrol. Earth Syst. Sci. 23, 1281-1304, 2019 | Source consultée (éq. 2 à 8, 12, 13 ; section 3.3) |
| Balbás J., Hernández-Dueñas G., « A positivity preserving central scheme for shallow water flows in channels with wet-dry states », ESAIM: M2AN, DOI 10.1051/m2an/2013106 | Source consultée : prépublication du 4 juin 2012 (éq. 1 à 4, 12) ; version publiée relue par le contradicteur (section 2, éq. 2.1 à 2.3) |
| Morales-Hernández M., Petaccia G., Brufau P., García-Navarro P., « Conservative 1D-2D coupled numerical strategies applied to river flooding: The Tiber (Rome) », Appl. Math. Model., DOI 10.1016/j.apm.2015.08.016 | Source consultée : manuscrit accepté (éq. 1 à 6, 26, 27, 40, sections 3 et 4) |
| Morales-Hernández M. et al., « A conservative strategy to couple 1D and 2D models for shallow water flow simulation », Computers & Fluids 81, 26-44, 2013 | Relevé indirect |
| Schippa L., Pavan S., 2008 ; Vázquez-Cendón M. E., « Improved treatment of source terms in upwind schemes for the shallow water equations in channels with irregular geometry », J. Comput. Phys., 1999 | Relevé indirect (cités par Hodges 2019) |

Vérification : rédaction initiale par Claude Opus, deux relectures de Codex (GPT-6) le 29 décembre 2026. La [deuxième relecture](../../../validation/reports/gates/r0/schema-2d/relecture-fiches/RELECTURE-FICHES-2.txt) a refusé son accord. Codex a repris la loi de tarage et le contrôle temporel, puis rejoué les témoins. Pour cette reprise, second fournisseur : non disponible (V4). Nouvel accord indépendant en attente.
