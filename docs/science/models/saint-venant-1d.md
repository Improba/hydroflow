# Fiche de modèle : Saint-Venant 1D et emboîtement à sens unique

| Élément | Valeur |
|---|---|
| Modèle | Écoulement à surface libre le long d'un bief, une dimension, sections en travers quelconques, pression hydrostatique |
| Lignes du produit | F-1D-001 et F-1D-002 ([PRODUCT.md](../../PRODUCT.md), section 4.3). Hors de cette fiche : F-1D-003 (réseau avec confluences, non placée), F-1D-004 et F-1D-005 (écartées, section 5) |
| Phase | Développement en D3, après le 2D et le passage sur carte graphique ([plan D3](../../plans/d3.md)) |
| Schéma numérique | Ouvert : orientation en section 5, fixé à l'entrée de D3 (lot D3-1) |
| État | Écrite en R0, avant tout code du 1D. Rien n'est calculé : ce qui suit est ce que le moteur devra prouver |
| Fiche sœur | [Saint-Venant 2D](shallow-water-2d.md) ; [limites](../limits.md), [matrice de validation](../validation.md), [protocole](../protocol.md) |

Cette fiche fixe ce que le modèle 1D calculera, ce qu'il suppose, où il est valide et, surtout, à quelle condition l'emboîtement à sens unique entre un bief 1D et une zone 2D est exact. Les sources qui ne sont pas encore dans la [bibliographie](../bibliography.md) sont citées en entier avec leur statut ; elles sont listées en section 9.

## 1. Ce que le modèle calcule

Le long de l'axe d'un bief et à chaque instant : la **cote de la surface libre**, supposée la même sur toute la largeur de la section, et le **débit** qui traverse la section. Il en déduit la hauteur au point bas, l'aire mouillée, la vitesse moyenne de la section, le nombre de Froude, les maxima et les instants d'arrivée.

Il ne calcule pas ce qui varie dans la section : ni répartition des vitesses entre le lit et les berges, ni pente transversale de la surface, ni débordement vers une plaine. Il ne calcule pas non plus un réseau de biefs, un ouvrage, un écoulement en charge.

## 2. Équations

Inconnues : l'aire mouillée `A` (m²) et le débit `Q` (m³/s). Données de chaque section, tabulées en fonction de la hauteur `zeta` (m) comptée au-dessus du point bas `zb(x)` (m) : la largeur `sigma(x, zeta)` (m), d'où l'aire, le périmètre mouillé `P` (m) et la largeur au miroir `B = sigma(x, h)` (m), où `h` est la hauteur au point bas. La cote de la surface est `eta = zb + h`. Forme conservative dite de Cunge et Liggett (Hodges 2019, éq. 4 à 7 ; Morales-Hernández et al. 2016, éq. 1 à 6 ; sources consultées) :

```text
d(A)/dt + d(Q)/dx = 0
d(Q)/dt + d(Q²/A + g I1)/dx = g I2 + g A (S0 - Sf)

I1 = intégrale de 0 à h de (h - zeta) sigma(x, zeta) d(zeta)          (m³)
I2 = intégrale de 0 à h de (h - zeta) d(sigma)/dx (x, zeta) d(zeta)   (m², dérivée à zeta fixé)
S0 = - d(zb)/dx      Sf = n² Q |Q| / (A² R^(4/3))      R = A / P
```

`g I1` est la poussée hydrostatique sur la section divisée par la masse volumique (m⁴/s²) ; `g I2` est la réaction des berges qui s'élargissent ou se resserrent (m³/s²) ; `g A S0` est le poids projeté sur l'axe ; `g A Sf` est le frottement de Manning, `n` en s/m^(1/3), `R` le rayon hydraulique (m). Chaque terme de la seconde équation est en m³/s². Le coefficient de quantité de mouvement de Boussinesq, que Hodges écrit `beta` devant `Q²/A`, vaut 1 ici (hypothèse H3).

Variantes de convention, à ne pas mélanger. (1) Si la largeur est tabulée en cote absolue `z` et non en hauteur `zeta`, la dérivée de `I2` est prise à `z` fixé et le second membre devient `g I2 - g sigma_b h d(zb)/dx`, avec `sigma_b` la largeur au point bas (Balbás et Hernández-Dueñas, éq. 1 et 2, source consultée, où `g` est inclus dans `I1` et `I2`). Le passage d'une forme à l'autre se vérifie par dérivation sous l'intégrale : les deux sont équivalentes. (2) Le choix de `R` varie : Morales-Hernández et al. 2016 prennent `R = A / B` pour donner à `n` le même sens en 1D et en 2D (source consultée).

Forme équivalente en cote de surface. La dérivation sous l'intégrale donne `d(I1)/dx = A d(h)/dx + I2` (déduction de la fiche, à relire). La seconde équation s'écrit donc aussi `d(Q)/dt + d(Q²/A)/dx = - g A d(eta)/dx - g A Sf` (Hodges 2019, éq. 3, source consultée). Au repos (`Q = 0`), la forme de Cunge et Liggett exige l'identité `d(I1)/dx = I2 + A S0` à toute cote, qui équivaut à `eta` constant (Hodges 2019, éq. 12 et 13). **La forme en cote de surface est la plus sûre pour l'équilibre au repos** : son terme source s'annule dès que `eta` est uniforme, quelle que soit la géométrie discrétisée, alors que la forme de Cunge et Liggett ne reste au repos que si la discrétisation de `I1`, `I2` et `S0` respecte l'identité à toute cote. Elle a deux défauts : toute la pression passe dans un produit non conservatif, dont la valeur dans un ressaut dépend de la discrétisation, et le 1D rectangulaire ne s'y écrit plus sous la forme de flux du 2D. Le choix est ouvert (section 5).

Célérité des ondes : `c = sqrt(g A / B)`. Nombre de Froude : `Fr = |Q| / (A c)`. Les vitesses caractéristiques sont `u - c` et `u + c`, avec `u = Q / A` (Balbás et Hernández-Dueñas, éq. 3 et 4 ; Morales-Hernández et al. 2016, éq. 40). La section est critique quand `Fr = 1`, soit `Q² B = g A³`.

**Cas rectangulaire de largeur constante.** Avec `sigma = b` constant : `A = b h`, `I1 = b h²/2`, `I2 = 0`. Si le rayon hydraulique vaut `R = h` (périmètre réduit au fond, ou `R = A / B`), la division par `b` donne, avec `q = Q / b` :

```text
d(h)/dt + d(q)/dx = 0
d(q)/dt + d(q²/h + g h²/2)/dx = - g h dz/dx - g n² q |q| / h^(7/3)
```

Ce sont exactement les équations de la [fiche 2D](shallow-water-2d.md) pour `qy = 0` et un écoulement sans variation selon `y`. C'est le contrôle croisé prévu (cas « 1D contre 2D » du [plan D3](../../plans/d3.md)) : un canal rectangulaire calculé en 1D doit redonner, à l'arrondi près, le 2D sur une rangée de mailles bordée de murs. Avec le périmètre complet `P = b + 2h`, le frottement des parois n'a pas d'équivalent en 2D et l'identité tombe : le cas doit donc fixer `R = h`.

## 3. Hypothèses

| N° | Hypothèse | Ce qu'elle écarte |
|---|---|---|
| H1 | Eau incompressible de masse volumique constante ; pression hydrostatique | Comme H1 et H2 de la fiche 2D |
| H2 | Écoulement unidirectionnel le long d'un axe ; pente de l'axe modérée | Méandres serrés, courants transversaux, recirculations |
| H3 | Vitesse uniforme dans la section (coefficient de Boussinesq égal à 1) | Lit composé où le lit mineur va plus vite que les berges |
| H4 | Surface horizontale dans la section | Dévers dans un coude, débordement d'un seul côté |
| H5 | Sections tabulées : aire, périmètre mouillé et largeur au miroir en fonction de la cote, interpolées entre sections | Géométrie entre deux sections levées autre que celle que l'interpolation suppose |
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
| Ressaut, onde de rupture dans le lit | Hauteurs et célérité valides, forme interne non résolue | Comme en 2D, si la discrétisation conserve la quantité de mouvement |
| Sections espacées de plus que la longueur des variations du lit | Douteux | H5 : le volume et le terme `I2` dépendent de l'interpolation |

## 5. Schéma numérique : orientation, ouverte

Orientation, fixée à l'entrée de D3 (lot D3-1) et seulement si le schéma 2D retenu par la décision d'architecture 0003 est de cette famille : volumes finis explicites, même flux numérique que le 2D, appliqué entre sections. Le but est que le 1D rectangulaire de la section 2 reproduise le 2D sur une rangée à l'arrondi près ; un schéma implicite est hors de D3.

Difficulté connue : l'équilibre au repos en canal non prismatique (Hodges 2019, section 3.3, source consultée). Options publiées, aucune n'est retenue ici :

| Option | Principe | Statut de la source |
|---|---|---|
| Remplacer `I2 + A S0` par la différence de `I1` à surface horizontale | Le repos est exact quelle que soit la discrétisation (Schippa et Pavan 2008, rapporté par Hodges 2019) | Relevé indirect |
| Reformuler en cote de surface et aire totale, géométrie linéaire par morceaux | Schéma central prouvé bien équilibré et positif, sec et mouillé traités (Balbás et Hernández-Dueñas, éq. 12, section 2.2) | Source consultée |
| Formes de volumes finis en pression piézométrique, sans `S0` | Hodges 2019, sections 4 et 5 | Source consultée |
| Traitement décentré des termes sources en géométrie irrégulière | Vázquez-Cendón 1999, J. Comput. Phys. | Relevé indirect |
| Reconstruction hydrostatique étendue aux sections quelconques | Généralisation de `audusse2004hydrostatic` | Hypothèse : aucune source ouverte ne l'établit pour une section quelconque |

## 6. Conditions aux limites

Construites comme en 2D, par l'état de la section intérieure voisine et la grandeur imposée. Le long de `dx/dt = u ± c`, on a `du ± (g/c) dh = [g (S0 - Sf) ∓ (u c / A) d(A)/dx à h fixé] dt` (déduction de la fiche, à relire par le contradicteur). Sur la dernière demi-maille, le second membre est négligé, comme dans la fiche 2D, et l'on emploie les invariants de Riemann généralisés `u ± Phi(h)`, avec `Phi(h) = intégrale de 0 à h de g / c d(zeta) = intégrale de 0 à h de sqrt(g B / A) d(zeta)`. En section rectangulaire, `Phi(h) = 2 sqrt(g h)`.

| Bord | Grandeur imposée | État de bord | Condition |
|---|---|---|---|
| Amont | Débit `Q_b > 0` | `h_b` racine de `Q_b / A(h_b) - Phi(h_b) = u_i - Phi(h_i)`, puis `u_b = Q_b / A(h_b)` | Régime fluvial au bord |
| Amont | Débit et cote | Les deux imposés | Régime torrentiel entrant |
| Aval | Cote `eta_b`, d'où `h_b` | `u_b = u_i + Phi(h_i) - Phi(h_b)` | Régime fluvial au bord |
| Aval | Loi de tarage `Q = T(eta)` | `h_b` racine de `T(zb + h_b) / A(h_b) + Phi(h_b) = u_i + Phi(h_i)` | Régime fluvial au bord |
| Aval | Aucune | État de bord égal à l'état intérieur | Exact en régime torrentiel sortant |

Pour le débit amont, la fonction `h -> Q_b / A(h) - Phi(h)` décroît strictement, de plus l'infini en `h = 0` : la racine est unique ; elle existe si la table de la section monte assez haut, sinon le moteur signale une donnée insuffisante. Pour la loi de tarage, `T / A` n'est pas monotone en général : existence et unicité sont ouvertes. Après calcul, le régime de l'état de bord est contrôlé et signalé s'il contredit la condition, comme en 2D.

## 7. Emboîtement à sens unique

Deux modèles se suivent dans le sens de l'alimentation : le modèle amont (1D ou 2D) est calculé d'abord, sans rien savoir du modèle aval, et l'histoire de son bord sert de condition d'entrée au modèle aval (2D ou 1D). C'est la ligne F-1D-002. L'interface est frontale en D3 : l'extrémité d'un bief contre une ligne de mailles. L'interface latérale (déversement par-dessus les berges) n'est pas couverte par cette fiche.

**Raisonnement par les caractéristiques.** En régime fluvial à l'interface (`Fr < 1`), une caractéristique (`u + c`) entre dans le modèle aval et une autre (`u - c`) en sort pour remonter vers le modèle amont. Le modèle aval, comme problème isolé, accepte donc une seule condition à son bord d'entrée. Imposer à la fois cote et débit surdétermine le problème : il est mal posé, et l'excès d'information produit des résultats non physiques (Morales-Hernández et al. 2016, section 4, source consultée). Si l'on n'impose que le débit, la cote à l'interface est fixée par le modèle aval, par sa caractéristique sortante ; le modèle amont, lui, a calculé sa propre cote avec la condition aval qu'il a fallu lui donner à l'interface (cote, loi de tarage ou sortie libre, choisie par l'utilisateur). Les deux cotes diffèrent : cet écart, et l'erreur qu'il entraîne sur le débit transmis et sur le remous que le modèle amont ne voit pas, est l'erreur de l'emboîtement. En régime torrentiel dans le sens de l'alimentation (`Fr > 1`, `u` dirigé vers le modèle aval), les deux caractéristiques entrent dans le modèle aval : il lui faut deux conditions, toutes deux fournies par le modèle amont, et celui-ci n'en demande aucune à ce bord. Rien de l'aval ne remonte : le sens unique ne perd aucune information.

**Condition de validité.** L'emboîtement à sens unique est exact, au sens où il coïncide avec un couplage dans les deux sens, si l'interface est en régime torrentiel dans le sens de l'alimentation, ou si elle est placée juste à l'aval d'une section de contrôle (section critique où `Q² B = g A³` : seuil, chute, resserrement) tant que cette section n'est pas noyée. Ailleurs, il porte une erreur qui doit être **mesurée** contre un calcul de référence tout 2D et **publiée** avec le résultat. Le cas « emboîtement contre tout 2D » et le test de falsification du [plan D3](../../plans/d3.md) (lots D3-2 et D3-5) en sont la preuve. Le moteur ne bascule jamais seul vers un autre modèle (F-1D-005 écartée) : il calcule et signale.

**(a) Contrôle de validité de l'interface, à chaque pas du modèle aval.**

| Grandeur | Définition | Verdict |
|---|---|---|
| Froude d'interface | Côté 1D : `Fr = |Q| / (A c)` à la section d'interface. Côté 2D : à partir de la vitesse normale à la ligne ; agrégation sur les mailles mouillées ouverte (moyenne arithmétique comme Morales-Hernández et al. 2016, éq. 40, minimum, ou moyenne pondérée par le débit) | Valide si `Fr > 1 + m` des deux côtés ; marge `m` ouverte |
| Sens de l'écoulement | Signe du débit normal à l'interface, positif dans le sens de l'alimentation, et part des mailles 2D en écoulement inverse | Violé dès qu'un débit inverse apparaît : le sens unique ne peut pas rendre l'eau |
| Section de contrôle | Déclarée par l'utilisateur, jamais devinée ; non-noyage contrôlé par la cote aval rapportée à la cote critique | Critère de noyage ouvert |
| Écart de cote | `eta_aval - eta_amont` à l'interface, série dans le temps | Nul par construction en régime torrentiel ; publié dans tous les cas |
| Durée de violation | Durée cumulée, plus longue période continue, part du volume transféré pendant la violation | Publiées ; seuil de tolérance ouvert |

**(b) Bilan du transfert.** `V_amont` est le volume sorti du modèle amont par son bord, intégré avec son propre flux numérique et ses propres pas ; `V_aval` est le volume entré dans le modèle aval par les arêtes de la ligne d'interface. L'écart `V_amont - V_aval`, rapporté à `V_amont`, doit rester à l'arrondi près : c'est l'invariant exact du cas « bilan d'interface ». Les pas des deux modèles diffèrent : le transfert porte donc des volumes intégrés sur chaque pas du modèle aval, non des débits instantanés échantillonnés ; la méthode d'interpolation en temps est ouverte. L'écart de flux de quantité de mouvement est publié à titre d'information : en régime fluvial, il n'est pas conservé.

**(c) D'une section 1D à une ligne de mailles 2D.** Le débit `Q` d'une section est réparti sur les mailles mouillées de la ligne, avec une somme égale à `Q` exactement. Options, non tranchées : débit unitaire uniforme sur la largeur mouillée ; débit proportionnel à `h` (vitesse uniforme) ; débit proportionnel à `h^(5/3)` (répartition d'un écoulement normal de Manning, hypothèse classique non relue à une source). La direction est normale à la ligne en D3. En sens inverse, du 2D vers le 1D, `Q` est la somme des flux normaux et la cote transmise, si elle est requise, est une moyenne dont la pondération est ouverte. La section 1D et la ligne 2D doivent décrire la même relation entre cote et aire : sinon le lac au repos à cheval sur l'interface (cas « repos d'interface ») ne tient pas.

**État de l'art et prix du sens unique.** Tous les couplages 1D-2D relevés sont dans les deux sens (relevé de l'état de l'art du projet, section 3). Morales-Hernández et al. 2016 adaptent l'échange au régime local : en fluvial une seule grandeur, la cote commune, en torrentiel masse et quantité de mouvement, ce qui rejoint le compte des caractéristiques (source consultée). Aucune publication trouvée ne fait du sens unique un objet d'étude avec un contrôle de validité publié. Le prix du sens unique est connu : en régime fluvial hors section de contrôle, le remous de l'aval n'atteint pas l'amont, et l'erreur n'est connue que par comparaison au tout 2D. Sa contrepartie : deux calculs indépendants, un bilan exact et simple à prouver, un calcul amont réutilisable pour plusieurs calculs aval. Le couplage dans les deux sens reste écarté (F-1D-004) ; cette fiche ne le rouvre pas.

## 8. Ce qui est ouvert

| Sujet | Fixé quand |
|---|---|
| Schéma : flux, reconstruction, forme des équations discrétisées (Cunge et Liggett ou cote de surface), traitement du sec | Entrée de D3, lot D3-1, après la décision 0010 du 2D |
| Définition de `R` dans le cas général (`A / P` ou `A / B`) | Entrée de D3, lot D3-1 |
| Interpolation de la géométrie entre sections levées | Entrée de D3, lot D3-1 |
| Existence et unicité de l'état de bord avec une loi de tarage | Entrée de D3, lot D3-1, relu par le contradicteur |
| Marge `m` sur le Froude, agrégation côté 2D, seuil de durée de violation, critère de noyage | Entrée de D3, lot D3-2, avant le premier code du couplage |
| Grandeur transmise en régime fluvial (débit pressenti, parce qu'il garde le bilan exact) | Entrée de D3, lot D3-2 |
| Répartition du débit sur la ligne de mailles, moyenne de cote du 2D vers le 1D, interpolation en temps | Entrée de D3, lot D3-2 |
| Interface latérale | À l'affermissement du plan D3 (section 11 du plan) |
| Seuils des dix cas et critère de bénéfice | Entrée de D3, lot D3-2 |

## 9. Sources citées hors de la bibliographie

| Référence | Statut |
|---|---|
| Hodges B. R., « Conservative finite-volume forms of the Saint-Venant equations for hydrology and urban drainage », Hydrol. Earth Syst. Sci. 23, 1281-1304, 2019 | Source consultée (éq. 2 à 8, 12, 13 ; section 3.3) |
| Balbás J., Hernández-Dueñas G., « A positivity preserving central scheme for shallow water flows in channels with wet-dry states », ESAIM: M2AN | Source consultée : prépublication du 4 juin 2012 (éq. 1 à 4, 12) ; référence publiée non vérifiée |
| Morales-Hernández M., Petaccia G., Brufau P., García-Navarro P., « Conservative 1D-2D coupled numerical strategies applied to river flooding: The Tiber (Rome) », Appl. Math. Model., DOI 10.1016/j.apm.2015.08.016 | Source consultée : manuscrit accepté (éq. 1 à 6, 26, 27, 40, section 4) |
| Morales-Hernández M. et al., « A conservative strategy to couple 1D and 2D models for shallow water flow simulation », Computers & Fluids 81, 26-44, 2013 | Relevé indirect |
| Schippa L., Pavan S., 2008 ; Vázquez-Cendón M. E., « Improved treatment of source terms in upwind schemes for the shallow water equations in channels with irregular geometry », J. Comput. Phys., 1999 | Relevé indirect (cités par Hodges 2019) |

Vérification : rédigée par un agent (Claude Opus) le 29 décembre 2026 ; équations et condition d'emboîtement non encore relues par le contradicteur.
