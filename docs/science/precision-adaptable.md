# Choisir la précision d’une étude et calculer les vagues

Note d’instruction pour la porte R0, 29 décembre 2026. Elle éclaire Q12, Q13 et CAP-6 de la
[référence du produit](../PRODUCT.md). Aucune ligne du catalogue ne change de statut.

## 1. Avis proposé à la porte

**Garder Saint-Venant 2D pour D1 et l’ordre des phases.** Pour une onde de rupture loin de
l’ouvrage, vérifier le front, l’arrivée et le maximum. Pour une houle, demander aussi la
distance ou la durée de propagation. Dans [l’essai de phase](../../validation/reports/gates/r0/dispersion.json),
une même onde satisfait la demande avec la physique 2D sur le trajet court et la manque
sur le trajet long. Même une résolution exacte des équations 2D laisserait cet écart.

**Q12. Il existe une voie mathématique pour les ondes lisses.** On peut enrichir la
description verticale d’un même écoulement et borner une erreur bien définie dans le cas
linéaire. Rien ici n’établit qu’une même famille couvre aussi une plaine inondable avec
rivage mobile, un mascaret et une vague qui se retourne. Garder F-ADP-001 à l’étude,
sans phase attribuée. La piste prioritaire pour l’hydraulique locale reste le multicouche
non hydrostatique. La hiérarchie en potentiel de la section 3 fournit un étalon analytique.

**Q13. Distinguer les preuves demandées pour chaque vague.** D1 porte l’onde longue.
À l’entrée de D4a, départager les modèles par la phase, l’amplitude et les mesures de canal.
À l’entrée de D4b, borner la recherche à un cas de choc sur une paroi si ce cas est retenu.
Le [plan de D4a](../plans/d4a.md) et le [plan de D4b](../plans/d4b.md) n’engagent pas encore
les lignes supplémentaires sur les vagues. Les cas de la section 5 sont des candidats.

## 2. Ce que peut signifier « un seul modèle »

Il faut préciser ce qui varie lorsque l’ingénieur demande plus de précision.

| Choix | Justification | Objection à lever |
|---|---|---|
| Affiner l’espace horizontal et le temps dans les mêmes équations | Testable dès qu’on dispose des résultats de D1 sur plusieurs grilles. | Un calcul convergé conserve les hypothèses de pression et de profil de vitesse de la [fiche 2D](models/shallow-water-2d.md). |
| Enrichir un potentiel de vitesse sur la verticale | Des espaces emboîtés donnent une hiérarchie naturelle, avec une théorie d’approximation pour les ondes régulières. | Le potentiel suppose un écoulement irrotationnel. Un champ 2D tourbillonnaire ne s’y plonge pas en ajoutant des coefficients. |
| Résoudre les vitesses de plusieurs couches et la pression non hydrostatique | Permet de représenter à la fois le cisaillement et la dispersion. Candidat pour D4a. | Il faut fournir des profils aux bords et résoudre la pression. Une seule couche non hydrostatique peut déjà être dispersive. Revenir au 2D exige d’expliciter la fermeture hydrostatique. |
| Suivre le volume d’eau dans des mailles 3D | Une fraction volumique peut décrire une nappe repliée. | Le coût à l’échelle de la vallée et la justesse des efforts locaux restent inconnus. La CFD généraliste est écartée. |

**Ce que dit la littérature.** Les trois derniers choix répondent à des questions différentes.
Les [modèles locaux](local-models.md) détaillent les équations et les alternatives.
Le [relevé multi-échelle](couplages-etat-de-l-art.md) fournit le contexte. Les travaux suivants
précisent les limites du rapprochement, sans établir de nouveauté pour HydroFlow.

- [Bonaventura et al.](https://arxiv.org/pdf/1707.04647) font varier localement le nombre
  de couches dans un cadre hydrostatique. Cela ne démontre pas la dispersion recherchée.
  [Kowalski et Torrilhon](https://arxiv.org/pdf/1801.00046) montrent aux figures 2 et 3
  que certaines troncatures en moments perdent l’hyperbolicité dans une partie de l’espace
  des états. Il faut vérifier que les vitesses caractéristiques restent réelles et la base
  de modes complète pour la fermeture choisie.
- [Perotto, section 3](https://www.numdam.org/article/M2AN_2006__40_3_469_0.pdf)
  traite une sortie choisie par l’utilisateur à l’aide d’un problème adjoint, qui mesure
  l’influence d’une perturbation sur cette sortie. L’exemple active ou supprime le terme
  convectif non linéaire de Saint-Venant. La référence fine reste un modèle réduit.
- [Firdaus et Behrens, prépublication](https://arxiv.org/html/2606.27562v1)
  appliquent localement une correction de pression dans un modèle moyenné en profondeur,
  avec des indicateurs de hauteur et de vitesse. Cette sélection spatiale ne fournit pas
  de borne sur l’heure d’arrivée demandée par un utilisateur.
- La [formulation multicouche de Popinet](https://www.sciencedirect.com/science/article/pii/S0021999120303831)
  sépare étapes hydrostatique et non hydrostatique. Une preuve de convergence vers des
  efforts d’impact pour le projet reste à construire.

Les trois premiers points s’appuient sur les passages consultés des articles. Pour le dernier,
seuls des extraits de la publication ont été accessibles lors de cette reprise.

### Deux obstacles que le raffinement seul ne lève pas

**Perte d’information au transfert.** Sur une verticale de hauteur `H`, posons
`s = z/H` depuis le fond. Les profils `u = U` et `u = U + a(2s−1)` donnent le même débit
par unité de largeur `HU`. En intégrant le carré des vitesses, on obtient pourtant
`HU²` et `H(U² + a²/3)` pour le flux advectif de quantité de mouvement par unité de masse
volumique et de largeur. La moyenne sur la largeur d’une section 1D perd une information
analogue. Un transfert qui ferme le bilan de volume peut donc se tromper sur les efforts.
C’est un contre-exemple algébrique, valable même avant toute discrétisation.

**Géométrie de l’eau.** Une colonne décrite par un fond et une cote contient un seul
intervalle vertical rempli d’eau. Si elle traverse une lame au-dessus d’une poche d’air
et de l’eau en dessous, elle doit en représenter deux. Aucune augmentation du nombre de
couches contiguës dans le premier intervalle ne suffit. Cela exclut cette représentation
pour la forme du jet. On peut encore étudier des grandeurs moyennes avec une fermeture
de dissipation, à valider séparément. Ces deux objections ne prouvent aucune impossibilité
pour toutes les formulations 3D.

## 3. Essai exécuté sur la dispersion d’une onde

**Question réfutable.** Pour une longueur d’onde et un horizon connus, peut-on choisir
le degré d’une approximation verticale sans consulter la solution exacte, puis vérifier
qu’elle tient la demande de phase ? L’erreur retenue est le décalage d’une crête, en
tours de phase cumulés, sans réduction modulo un tour. La référence est une onde de
gravité linéaire en eau incompressible, non visqueuse et irrotationnelle, au repos avant
perturbation, à fond horizontal fixe, sans capillarité. L’onde est monochromatique.
Les variables horizontales et le temps sont continus.

### Référence et dérivation

Posons `x = kH > 0`, où `k = 2π/λ`, et `D = ω² H/g`. Pour un mode horizontal sinusoïdal,
l’équation de Laplace du potentiel devient `f'' = x² f` en la variable verticale `s`.
L’imperméabilité impose `f'(0) = 0`. Avec la normalisation `f(1) = 1`, les conditions
linéaires de surface `∂t η = ∂z φ` et `∂t φ = −gη` donnent `D = f'(1)`.
Ainsi `f(s) = cosh(xs)/cosh(x)` et `D = x tanh(x)`.

[Nemoto et Iguchi, sections 1 et 2](https://arxiv.org/pdf/1705.08872) donnent la célérité
correspondante et l’approximation de Padé obtenue avec les puissances paires dans le
modèle d’Isobe-Kakinuma. Le [théorème 2.5 d’Iguchi](https://arxiv.org/pdf/1803.09236)
borne aussi une erreur non linéaire en régime peu profond sous des hypothèses de régularité,
de profondeur strictement positive et sur un intervalle de temps déterminé. La constante
de cette estimation asymptotique ne fixe pas une tolérance d’usage.

**Encadrement dérivé pour cet essai.** Définissons
`E(v) = ∫₀¹ [(v')² + x²v²] ds`, avec `v(1) = 1`.

1. Le minimum sans contrainte au fond est `E(f) = f'(1) = D`.
2. En imposant aussi `v(0) = 0`, le minimum est atteint par
   `w(s) = sinh(xs)/sinh(x)` et vaut `w'(1) = x coth(x) = x²/D`.
   Ce second problème est un auxiliaire mathématique. La condition physique au fond reste
   celle de la première ligne.
3. En effet, pour chacun des deux candidats `v`, l’intégration par parties donne
   `E(v) = [v v']₀¹`. Pour toute variation admissible `r` nulle en surface, le terme croisé
   est nul car `v'' = x²v` et `[r v']₀¹ = 0`. Donc `E(v+r) = E(v)+E(r)`.
4. Appelons `Uₙ` le minimum sur les puissances paires de 0 à `2n`, et `Vₙ` celui sur
   les puissances impaires de 1 à `2n+1`. Restreindre les espaces augmente les minima.
   Avec `Lₙ = x²/Vₙ`, on a donc `Lₙ ≤ D ≤ Uₙ`. Les intervalles se resserrent au sens
   large par inclusion des espaces. Les séries de cosh et sinh tronquées puis normalisées
   convergent avec leurs dérivées sur cette colonne pour chaque `x` fixé.

Au niveau zéro, `U₀ = x²` donne Saint-Venant et `L₀ = x²/(1+x²/3)` la dispersion de
Serre-Green-Naghdi linéarisé. Ce rapprochement porte sur les fréquences.
Pour `x` petit, `√(U₀/D)−1 = x²/6 + O(x⁴)`. Même faible, ce biais s’accumule.

### Protocole, résultat et moyen de contrôle

Pour `M` périodes de la référence, l’erreur du modèle supérieur et sa borne valent

```text
eₙ = M (√(Uₙ/D) − 1)     Bₙ = M (√(Uₙ/Lₙ) − 1)     0 ≤ eₙ ≤ Bₙ
```

Le choix emploie `M` comme paramètre d’essai, sans calculer la période exacte. Pour un
horizon fixé en secondes `T`, on emploierait plutôt
`T √(g/H) (√Uₙ−√Lₙ)/(2π)`. Le jeu d’essai demande un huitième de tour, soit une crête
localisée à un huitième de longueur d’onde près. C’est une entrée synthétique destinée à
exercer la décision, sans valeur de seuil métier.

- Entrées fixées dans le programme avant exécution, `x ∈ {1/10, 1/4, 1, 3, 10, 30}`,
  `M ∈ {1, 20}`, `n = 0…4`. Prendre le premier niveau tel que
  `Uₙ ≤ Lₙ (1 + 1/(8M))²`, ou indiquer « aucun niveau dans le budget ».
- Réfutation si la référence sort de l’intervalle, si celui-ci s’élargit ou si la décision
  accepte une phase hors demande. Le témoin fautif force les deux bornes à la valeur
  hydrostatique pour `x = 1, M = 1`. Il doit produire une fausse acceptation détectée.
- [Rapport calculé](../../validation/reports/gates/r0/dispersion.json). Comparer
  `bound_turns` à `error_turns` et `certified` à `within_request`.
  Les contrôles tiennent et le témoin est rejeté. Pour `x = 1/4`, le changement de durée
  suffit à rendre nécessaire un enrichissement dans cette famille. Pour le cas le plus
  court en longueur d’onde et le plus long en temps, même le dernier niveau échoue
  face à la solution exacte. La valeur `null` conserve ce refus. En général, le seul
  dépassement de la borne demandée laisserait la question ouverte.

**Recalcul sans logiciel hydraulique.** Pour chaque liste d’exposants, former la matrice
`Aᵢⱼ = ij/(i+j−1) + x²/(i+j+1)` en posant le premier terme nul quand `ij = 0`.
Résoudre `A y = 1` avec un vecteur de uns. Le minimum vaut `1/Σyᵢ`, car le vecteur de
coefficients `y/Σyᵢ` minimise la forme quadratique sous la contrainte de somme unité.
Pour la référence, prendre `a = 2x` et sommer `exp(a)` jusqu’au degré 300. Le reste est
positif et majoré par `(a³⁰¹/301!)/(1−a/302)` par comparaison géométrique.
Appliquer aux deux extrémités la fonction croissante `z ↦ x(z−1)/(z+1)`.
Toutes les décisions sont alors des comparaisons rationnelles. Les décimales du rapport
sont arrondies pour lecture.

Pendant R0, depuis la racine du dépôt, le programme jetable se rejoue ainsi.

```sh
HYDROFLOW_LOT=R-A2 python3 -I -B ../conception/essais/science/multi-echelle/dispersion.py |
  cmp - validation/reports/gates/r0/dispersion.json
```

Après nettoyage du prototype, on peut contrôler directement les fractions publiées.
Pour chaque ligne, initialiser `v = 0` et itérer `v ← x²/(2j−1+v)` de `j = r` à 1 en
ordre décroissant. Les fractions obtenues avec `r = 2n+1` et `r = 2n+2` doivent retrouver
respectivement `upper` et `lower`. Cette seconde écriture a été recoupée sur le jeu fini.
La justification des bornes repose sur les minima d’énergie.

**Portée.** Le nombre de degrés polynomiaux diffère du nombre de couches d’un autre
schéma. Ici la profondeur est partout la même. La formule exacte suffirait à elle seule
pour propager cette onde. L’essai teste la possibilité de borner une erreur de troncature
verticale. Il ne valide ni une carte de raffinement, ni l’amplitude, ni la vitesse de groupe
d’un paquet d’ondes, ni un calcul HydroFlow. Remplacer `H` par la profondeur locale en
fond variable et appliquer la formule maille par maille serait une conjecture supplémentaire.

### Peut-on faire varier la précision au milieu du canal ?

**Un même modèle peut réfléchir une onde sur une frontière purement numérique.**
Le [second essai](../../validation/reports/gates/r0/raccord-vertical.json) garde les mêmes équations
linéaires et la même profondeur partout. Seul l’ordre de la représentation verticale change
brusquement à l’abscisse zéro. La solution physique dans ce canal infini ne réfléchit rien.
Le test isole ainsi le défaut du raccord, même avec une résolution horizontale continue.

Part du flux d’énergie incident renvoyée vers l’amont, en pourcentage, pour une onde venant de la gauche.
Le paramètre de fréquence est fixé par le nombre d’onde exact, distinct des nombres d’onde calculés.

| k exact × H | Niveau 0 vers 3 | Niveau 1 vers 3 | Niveau 2 vers 3 |
|---:|---:|---:|---:|
| 1 | 0,442 | 0,0000017 | < 0,000001 |
| 3 | 5,694 | 0,0374 | 0,0000038 |
| 10 | 18,223 | 2,588 | 0,137 |

**Conséquence pour la physique unifiée.** Pour une vague courte, garantir la phase loin du raccord
et conserver l’énergie totale ne suffit pas. Une part de cette énergie repart dans la mauvaise direction.
Comparer le retour au calcul uniforme avant d’accepter une zone. Proposer d’enrichir aussi l’amont
ou de déplacer le raccord, puis mesurer à nouveau le retour. Le tableau compare deux demi-canaux,
il ne mesure pas l’effet d’une succession de petites marches. Le test ne tranche pas le choix d’une
fermeture non hydrostatique pour des écoulements avec cisaillement.

**Reproduction.** Longueurs en unités de profondeur, temps harmonique en exp(−iωt).
Prendre les polynômes pairs de Legendre sur [0,1] multipliés par √(4j+1) pour les degrés 2j.
Ce choix orthonormal est une autre base du même espace que celui de la section 3.
Fixer D = x tanh(x) commun aux deux côtés. Pour chaque niveau diagonaliser la matrice symétrique

```text
Kᵢⱼ = ∫₀¹ pᵢ′ pⱼ′ ds − D pᵢ(1) pⱼ(1).
```

L’intégration par parties verticale avec la condition de surface donne pour chaque amplitude
a″ = μa, où μ est sa valeur propre. Il y a une valeur négative par côté, car la perturbation
négative est de rang un et le mode constant donne une forme négative. Le noyau est nul pour D > 0
(tester sur la constante puis sur le vecteur lui-même). Écrire le mode propagatif avec
k = √(−μ) et conserver tous les modes décroissants de taux √μ pour les valeurs positives.

- À gauche, ajouter à exp(ik gauche X) de coefficient un le mode réfléchi et les exponentielles
  décroissant vers −∞. À droite, ne garder que le mode sortant et les exponentielles décroissant vers +∞.
- À X = 0, égaler les traces du potentiel dans le plus grand espace. Égaler les dérivées selon X
  en projection sur le plus petit. Résoudre le système complexe carré ainsi formé.
- Pour les coefficients modaux réfléchis r et transmis t, calculer R = |r|² et
  T = (k droit / k gauche) |t|². Le flux est proportionnel à la partie imaginaire de
  l’intégrale du potentiel conjugué fois sa dérivée horizontale. La trace commune appartient
  au petit espace, donc le raccord conserve ce flux. Les modes évanescents s’annulent à l’infini.

Les 24 configurations respectent R + T = 1 et la réciprocité en énergie à 10⁻¹⁰ près.
Les raccords identiques donnent R inférieur à 10⁻²⁰. En majorant de 10 % le flux reçu
dans l’équation du raccord 0 vers 3 à x = 1, le résidu du système reste minuscule mais le
bilan énergétique manque de 8,98 %. Ce témoin impose de contrôler les deux quantités.

## 4. Proposition d’essai CAP-6 sur le futur calcul 2D

**Définir l’erreur demandée.** Une consigne exploitable désigne une grandeur `J`, sa
zone, son intervalle de temps, son unité, une tolérance absolue `ε` et une référence.
Par exemple, la hauteur moyenne sur une parcelle pendant un créneau et l’heure du premier
franchissement d’un niveau en une sonde sont deux cibles distinctes. Pour chaque sortie,
relier par différences successives les valeurs obtenues avec

1. les entrées réelles puis les entrées disponibles,
2. la physique de référence puis la fermeture retenue,
3. les conditions de bord de référence puis celles transmises au zoom,
4. les équations continues puis leur approximation en espace et en temps,
5. le calcul discret résolu exactement puis celui arrêté à la précision numérique choisie.

À sorties comparables, la somme des différences signées donne l’écart total par
télescopage. La somme des valeurs absolues le majore si chaque terme est connu ou borné.
L’attribution dépend de l’ordre choisi. Les données réelles et la physique de référence
sont souvent inconnues. Une variation entre scénarios de bathymétrie exprime alors une
sensibilité. Les termes inconnus doivent rester visibles et empêchent de conclure sur
l’erreur totale. Raffiner la grille en changeant le terrain mélange déjà deux termes.

### Cible chiffrable pour R-SYN, à discuter avant tout résultat du moteur

**Essai proposé.** Sur [A12, onde simple lisse](../../validation/cases/a12-onde-simple/case.toml),
prendre les trois résolutions et l’instant final déjà spécifiés, avant formation du choc.
Pour chaque orientation et chaque rangée, comparer les moyennes de hauteur sur la bande.
Définir `E₂ₙ` comme la norme L1 de l’erreur sur la grille fine divisée par la longueur de
la bande, en mètres. Utiliser les moyennes analytiques de cette grille. Pour l’estimation,
cacher les valeurs analytiques et prendre

```text
dₙ = moyenne des |hₙ − Pₙ h₂ₙ|        Pₙ = moyenne par paires de cellules fines
η₂ₙ = dₙ / (2ᵖ − 1)                    p = 1 fixé par le schéma envisagé
```

Si le terme dominant d’erreur est une fonction lisse commune multipliée par le pas à
la puissance `p`, la différence enlève le champ exact et laisse ce facteur. C’est une
hypothèse asymptotique à éprouver, sensible aux annulations par projection. Conserver
les deux paires de grilles. Aucune estimation sur une direction ne doit en masquer une autre.

**Proposition pour CAP-6 limité à ce contrôle.** Demander sur chaque paire que
`E₂ₙ/2 ≤ η₂ₙ ≤ 2 E₂ₙ`. Le facteur deux correspond, à l’ordre un, à l’erreur attendue
d’un cran de résolution. C’est une proposition de précision de l’estimateur, à arbitrer
en [section 1.5 du produit](../PRODUCT.md), indépendante des seuils du corpus.
Avec une enveloppe expérimentale `2η₂ₙ`, compter les acceptations à tort
(`2η₂ₙ ≤ ε < E₂ₙ`), les refus à tort et les abstentions, en publiant les paires
`(2η₂ₙ, E₂ₙ)` pour toute valeur de `ε`. Viser zéro acceptation à tort sur ces paires
et refuser une méthode qui s’abstient partout. Si l’erreur exacte est nulle, rapporter
les écarts absolus et tester l’invariant séparément. Ce contrôle ne qualifie ni une
sonde ponctuelle, ni un cas réel, ni la localisation du raffinement.

**Témoin d’échec.** Ajouter à titre de contrôle un même biais constant de hauteur aux
deux solutions d’une paire. La différence ne bouge pas, mais l’erreur vraie peut être
arbitrairement grande. L’estimateur de discrétisation seul doit échouer comme estimateur
total. Ne pas l’étendre aux autres sources d’erreur en multipliant sa marge.

### Fronts, rivages et chocs

Déplacer un saut de hauteur `a` d’une distance `δ` donne une erreur L1 de `|aδ|`
en coupe et une erreur maximale de `|a|` pour tout déplacement non nul. Entre les deux
positions, une sonde peut donc se tromper de toute la hauteur du saut. Même pour une
courbe lisse, convertir une erreur de hauteur en erreur de temps par division par la pente
demande une pente bornée loin de zéro et un franchissement isolé.
[Une analyse de systèmes hyperboliques en une dimension](https://arxiv.org/pdf/2305.01340)
donne des estimations sous hypothèses de stabilité, y compris en présence de discontinuités.
La remarque 3.5 signale des constantes inaccessibles. On ne peut en déduire une garantie
pour la 2D avec fond, frottement et zones sèches.

Sur A05, évaluer séparément la position du choc et l’erreur intégrée. Sur A06, le bord
de la détente de Ritter atteint continûment la profondeur nulle. Ce front sec diffère du
choc de Stoker sur fond mouillé. Distinguer sa position théorique du premier franchissement
d’un seuil de hauteur positif, comparé au même seuil sur la solution exacte. Publier
la sensibilité au seuil et à la cadence de sortie. Au voisinage d’un choc ou d’un
assèchement, toute annonce de précision garantie par l’essai lisse est un échec du dispositif.

### Comment éprouver les zones proposées

En D3, si le zoom F-2D-006 est retenu, comparer sur une même question et un même terrain
un calcul uniforme grossier, un zoom proposé et un calcul uniformément fin. Garder la
solution analytique si elle existe. À défaut, l’écart au fin mesure seulement un accord.
Marquer des zones contribuant à la sortie, y compris sur le trajet amont des ondes.
Avant recalcul, montrer la carte, le motif, le coût estimé et les hypothèses, puis laisser
l’ingénieur accepter, déplacer ou refuser les zones. Rejouer la carte validée.

Comparer l’erreur sur la sortie, la mémoire maximale et le temps total, estimation comprise.
Éloigner l’interface et répéter. Confronter les volumes transmis, les flux de quantité de
mouvement et l’onde réfléchie. Tester un obstacle aval qui renvoie une onde vers l’amont.
Si le retour influence la sortie et manque dans le parent, le zoom à sens unique est
inadéquat, même à bilan fermé. La [condition sur les caractéristiques du bief](models/saint-venant-1d.md)
concerne une interface hyperbolique. Elle ne garantit pas l’indépendance d’une résolution
elliptique de pression. L’essai échoue si le zoom manque la demande que le fin satisfait
ou s’il n’apporte aucun gain de coût à qualité comparable. Garder alors le calcul uniforme
sur ce cas. Le couplage à double sens et le changement de physique silencieux restent écartés.

## 5. Vagues et cas à soumettre aux portes

Ces propositions séparent la vérification des équations par solution connue et la
validation physique par mesures. Aucune donnée externe n’a été importée. Pour chaque
banc, contrôler les fichiers, les droits, la géométrie, le signal incident, les incertitudes
et la synchronisation, puis figer au manifeste l’empreinte des données retenues et
préenregistrer les métriques et seuils selon le [protocole](protocol.md). Les figures
publiées seules ne suffisent pas.

| Ligne et échéance | Expérience candidate | Ce qui ferait échouer l’interprétation |
|---|---|---|
| F-2D-008, D1 | Après A05 et A06, essayer la rupture transitoire 1 de Cordoue, aval ouvert, [table 3 de l’article](https://www.nature.com/articles/s41597-024-03135-0) et [jeu ROLLER](https://zenodo.org/records/10581318). Comparer trajectoire du front, arrivée et maximum aux abscisses effectivement observées, en distinguant la zone de courbure forte. | Le cas M01 de la [matrice](validation.md) traite actuellement un ressaut stationnaire. Il ne couvre pas cette propagation. Si la série transitoire manque ou est insuffisante, la preuve à mesures reste ouverte. Garder le résultat même en échec. Le [Reyran actuel](../data/malpasset.md) ne reconstitue pas le fond historique. |
| F-LOC-006, D4a, houle | Commencer par la phase sur fond plat. Puis confronter la houle régulière WC1 au-dessus de la barre d’[Aalborg](https://zenodo.org/records/15049542), partie expérimentale. Mesurer phase entre sondes, atténuation et harmoniques transmis. | Une bonne hauteur maximale peut masquer une mauvaise phase. Une sortie CFD du même jeu ne tient pas lieu de mesure. |
| F-LOC-006, D4a, impulsion | Vérifier si le [jeu de trains d’ondes d’impulsion](https://zenodo.org/records/3444029) fournit des sondes distinctes avant la remontée sur pente. Imposer une onde incidente documentée, réserver les sondes aval pour l’arrivée de l’enveloppe et la hauteur des crêtes. | Une cote initiale seule ne fixe pas le sens de propagation. Préciser aussi la vitesse ou le potentiel compatible. Écarter le jeu pour cette question si le signal incident et les observations indépendantes ne sont pas séparables. |
| F-LOC-008, D4a | Reprendre le principe de [l’intumescence de canal par fermeture rapide](https://staff.civil.uq.edu.au/h.chanson/reprints/Leng_Chanson_ejmbf_2017.pdf). Comparer vitesse du front, première crête et période des ondulations secondaires dans le régime ondulé. | Les fichiers ouverts restent à identifier. Un ressaut stationnaire ne vérifie pas ce train d’ondes mobile. Les oscillations doivent persister à phase convergente sous raffinement, puis correspondre aux mesures. |
| F-LOC-007, D4b | Candidat unique pour un impact, [WALOWA, forces et pressions sur mur vertical](https://zenodo.org/records/2843140). Choisir un événement reproductible et comparer arrivée, résultante normale mesurée et intégrale temporelle de cette force sur une fenêtre fixée. | Comparer les pics seulement à bande passante documentée. Vérifier la stabilité du profil sableux avant et après essai. Si sa variation est déterminante, exclure ce cas à fond fixe. Une pression ponctuelle ne donne pas seule la force totale. |

Les notices de Cordoue, d’Aalborg et des trains d’impulsion ont été retrouvées par extraits
des sources primaires. L’article sur l’intumescence et la notice WALOWA ont été consultés
directement. Aucun de ces candidats n’est qualifié ici.

**Choix restant à instruire.** En D4a, comparer le multicouche à une formulation moyennée
de type Serre-Green-Naghdi aux mêmes longueurs d’onde, précision et durée. Faire varier
séparément la résolution verticale, le pas horizontal, le pas de temps et la tolérance de
pression. Mesurer la dispersion après discrétisation, les réflexions aux bords et le coût
complet. Si l’onde incidente a déjà été dissipée par le parent 2D, imposer des conditions
indépendantes dans l’essai local ou déclarer les données insuffisantes. Le fond reste fixe.
La création d’une vague par un glissement exigerait de spécifier une source mobile et
son travail sur l’eau, hors périmètre.

En D4b, un calcul local de fraction volumique avec projection est le premier candidat
pour une nappe repliée. Un accord sur l’impulsion ne prouve ni le pic d’impact ni la
forme du déferlement. Qualifier cette forme exigerait en plus des observations
spatio-temporelles synchronisées de la surface. Si la compression de l’air piégé gouverne
l’effort, les hypothèses incompressibles doivent être remises en cause. Garder le statut
de recherche du cas et ne pas généraliser aux autres ouvrages.

**Vérification.** Note et essai produits par un agent Codex GPT-6 le 29 décembre 2026.
Recoupement algébrique par programme et confrontation aux publications indiquées.
La référence analytique est indépendante des minima d’énergie. Les deux calculs ont
le même auteur. Un autre modèle (GPT-6.2 Astra, second fournisseur : non disponible)
a recoupé les 120 fractions, les décisions et les 12 choix de niveau. Il a aussi retrouvé
les deux premières réflexions à x = 3 à 10⁻¹⁴ près, en monômes pairs et par élimination
des amplitudes modales. Aucune validation d’un moteur, aucun
gain de vitesse mesuré et aucune garantie après choc.
