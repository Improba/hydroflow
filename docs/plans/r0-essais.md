# R0 : essais techniques

| Élément | Valeur |
|---|---|
| Phase | R0, consolidation : essais E0 à E7 |
| État du plan | `actif` |
| Date | 29 décembre 2026 |
| Plafond (V2) | Deux jours par essai. À l'échéance, le choix le plus simple est retenu et la question est rouverte plus tard |
| Plan principal | [r0.md](r0.md) : but, conditions d'entrée, vagues, porte, nettoyage de phase et clôture |
| Sources | Dossier de conception, version 1.0 : plan de réalisation (essais techniques), analyse d'architecture. Conventions : [conventions.md](conventions.md), résumées par le [guide](README.md). Numéros T, V, X, O : [decisions.md](decisions.md) |

## 1. But

Trancher les choix techniques ouverts par des essais, pas sur le papier. La recherche est libre, mais bornée.

## 2. Règles communes aux essais

1. Un essai, c'est une question, deux jours, un jeu de données, des mesures, puis une décision d'architecture courte (30 lignes au plus) que relit le contradicteur.
2. Le code d'essai est jetable. Il vit dans `conception/essais/<sujet>/`, hors du dépôt, et il est détruit au nettoyage de fin de R0.
3. Les mesures sont produites par un programme et copiées sous `validation/reports/gates/r0/` avant la destruction du prototype. La décision les cite.
4. La décision dit : la question, les candidats, les mesures, le choix, ce qui reste non mesuré, et ce qui ferait rouvrir la question.
5. Aucune dépense, aucun compte créé, aucune offre payante (V3, V18).
6. La PR d'un essai ne contient que la décision, les mesures, et au besoin une extension de `scripts/clean.sh`. Elle est « technique ».
7. Agent proposé par défaut : Architecture, Fable pour le choix, Opus pour le prototype ; Exécution (Sonnet) pour les mesures ; Contradicteur pour la relecture de la décision.
8. Les outils tiers d'un essai tournent dans un conteneur étiqueté, à partir d'une image figée par empreinte (GDAL, QGIS), ou dans un environnement Python isolé sous `.work/` (xarray), jamais par une installation système : aucun agent ne peut installer un paquet système. Relevé du 29 décembre 2026 : QGIS, GDAL, xarray et sympy ne sont pas installés sur la machine de référence. Si un lecteur tiers ne peut pas tourner ainsi en une demi-journée, l'essai conclut avec les autres lecteurs, et la décision le dit.

| Essai | Vague | Question | Tranche | Sert à |
|---|---|---|---|---|
| E0 | 1 | Que reprendre de GazFlow, et quel cadre d'interface ? | O4 | D0 (front), D2, D6 |
| E2 | 1 | Lit-on les rasters réels en Rust pur ? | O5 | D2 (import du terrain) |
| E3 | 1 | Zarr v3 convient-il comme format des champs ? | O5 | D0 (stockage) |
| E4 | 1 | Une seule définition Rust peut-elle produire tous les contrats ? | O5 | D0 (contrats) |
| E7 | 1 | La CI tient-elle 5 minutes avec les vraies dépendances ? | O6 | D0 (jobs `rust` et `front`) |
| E1 | 2 | Quel moteur de rendu sert le mieux le studio ? | O3 | D2 (studio) |
| E5 | 2 | Un binaire statique tient-il la performance sur un autre système ? | aucun point O | C1, D6 |
| E6 | 2 | Quelle bibliothèque de courbes ? | Question Q4 de `docs/PRODUCT.md` | D2 (courbes) |

## 3. Essais de la vague 1

### E0. Réemploi de GazFlow et cadre d'interface

| Champ | Contenu |
|---|---|
| Objectif | Savoir ce qui se reprend de GazFlow (enveloppe de bureau, empaquetage Linux et Windows, squelette de serveur, composants de carte), et si React est le bon choix face à Vue, déjà maîtrisé |
| Agent proposé | Par défaut (règle 7) |
| Dépend de | S0 |
| Fichiers | Décision « cadre d'interface » dans `docs/architecture/adr/`, `docs/architecture/reuse.md` (inventaire commenté) |
| Sert | technique |
| Preuve | Inventaire produit par commande sur un clone de GazFlow (fichiers, tailles, dépendances de chaque brique candidate), avec le coût de reprise estimé brique par brique. L'inventaire cite des chemins relatifs à la racine de GazFlow : aucun chemin absolu de la machine n'entre dans le dépôt |
| Nettoyage | Commun ; aucune copie de GazFlow ne reste sous la racine temporaire |

Étapes :

1. Lire GazFlow en lecture seule, depuis son dépôt public `https://github.com/Improba/gazflow`, cloné sous `.work/`. Un clone déjà présent sur la machine peut servir, s'il est trouvé par son dépôt distant et non par son chemin. Rien n'y est modifié.
2. Dresser l'inventaire : ce qui est générique, ce qui est lié au métier du gaz, ce que coûterait la reprise.
3. Comparer React et le réemploi du front Vue sur trois critères : coût de départ, composants de carte et de courbes disponibles pour les candidats de E1 et de E6, poids dans la CI.
4. Écrire la décision. La conception ne donne pas de valeur par défaut : si l'essai ne conclut pas à l'échéance, le choix le plus simple est retenu et la question est rouverte plus tard.

### E2. Lecture des rasters

| Champ | Contenu |
|---|---|
| Objectif | Savoir si les rasters réels de l'IGN se lisent en Rust pur, sans bibliothèque native |
| Agent proposé | Par défaut |
| Dépend de | R-C1 (extrait et dalle inscrits au manifeste) |
| Fichiers | Décision « lecture des rasters » dans `docs/architecture/adr/` |
| Sert | technique |
| Preuve | Sortie du prototype sur un extrait du service raster et sur une dalle téléchargée : dimensions, emprise, système de coordonnées lu dans les géoclés, valeur d'absence, statistiques d'altitude, comparées à celles de GDAL, exécuté dans une image de conteneur figée et étiquetée |
| Nettoyage | Commun |

Étapes :

1. Lire l'extrait et la dalle : compression, prédicteur, géoclés, valeurs absentes, zones sans donnée.
2. Comparer les valeurs lues à celles de GDAL, exécuté en local dans un conteneur étiqueté (règle 8).
3. Décider. Repli si l'essai échoue : une bibliothèque native isolée dans une crate optionnelle, hors du moteur et hors de la CI.

### E3. Format des champs

| Champ | Contenu |
|---|---|
| Objectif | Savoir si Zarr v3 convient comme format des champs calculés |
| Agent proposé | Par défaut |
| Dépend de | S0 |
| Fichiers | Décision « format des champs » dans `docs/architecture/adr/` |
| Sert | technique |
| Preuve | Un champ écrit depuis Rust est relu par xarray, par QGIS et dans le navigateur, avec des empreintes de valeurs égales ; durée de compilation et liste des fonctions activées de la bibliothèque ; résultat de la construction en binaire statique |
| Nettoyage | Commun ; environnements Python et conteneurs des lecteurs tiers, étiquetés |

Étapes :

1. Écrire un champ à trois dimensions (temps, y, x) par blocs, depuis Rust.
2. Le relire par les trois lecteurs tiers, et comparer les valeurs par programme : xarray dans un environnement Python isolé sous `.work/`, QGIS dans une image de conteneur figée et étiquetée, le navigateur piloté par programme (règle 8).
3. Fixer les fonctions activées de la bibliothèque : par défaut elle compile deux bibliothèques C, ce que le moteur et la CI doivent éviter.
4. Vérifier la compatibilité avec un binaire statique.
5. Décider. Hypothèse de la conception : Zarr v3, sous réserve de cet essai. Si l'essai l'écarte ou ne conclut pas, le choix le plus simple est retenu et la question est rouverte plus tard.

### E4. Chaîne de contrats

| Champ | Contenu |
|---|---|
| Objectif | Savoir si une seule définition Rust peut produire le schéma d'étude, la description OpenAPI, les types TypeScript et les outils MCP |
| Agent proposé | Par défaut |
| Dépend de | S0 |
| Fichiers | Décision « chaîne de contrats » dans `docs/architecture/adr/` |
| Sert | technique |
| Preuve | Sortie d'un comparateur : pour un même type, les quatre sorties sont générées et leurs divergences sont listées (nom, type, caractère obligatoire, valeurs par défaut) ; coût de compilation mesuré |
| Nettoyage | Commun |

Étapes :

1. Définir un type d'essai représentatif (une section du fichier d'étude) et générer les quatre sorties par les chaînes candidates.
2. Lister les divergences entre les sorties et mesurer le coût de compilation.
3. Fixer la révision du protocole MCP visée : la révision sans état, avec le SDK Rust officiel, les calculs longs étant bâtis sur les identifiants de run du produit.
4. Décider. La conception ne donne pas de valeur par défaut : si l'essai ne conclut pas à l'échéance, le choix le plus simple est retenu et la question est rouverte plus tard.

### E7. CI réaliste

| Champ | Contenu |
|---|---|
| Objectif | Savoir si la CI tient 5 minutes avec les vraies dépendances, et caler les budgets et l'exception à cache froid (V10) |
| Agent proposé | Par défaut ; Exécution (Sonnet) relève les durées sur GitHub |
| Dépend de | S0 |
| Fichiers | Décision « budgets de CI » dans `docs/architecture/adr/`, `docs/testing.md` (budgets mesurés), `scripts/clean.sh` (partie GitHub : caches et artefacts du dépôt), `scripts/tests/` |
| Sert | technique |
| Preuve | Durées relevées par programme sur les exécutions GitHub d'une branche jetable : chaque job à cache chaud et à cache froid, trois exécutions de chaque |
| Nettoyage | Branche jetable supprimée sur GitHub, caches et artefacts GitHub de l'essai supprimés par `scripts/clean.sh`, compte rendu dans la PR |

Étapes :

1. Construire un workspace canari qui tire les dépendances pressenties (serveur, contrats, MCP, archive, parallélisme) et un front avec le moteur de rendu candidat le plus lourd.
2. Le pousser sur une branche jetable du dépôt, jamais fusionnée, avec un workflow d'essai, et mesurer sur la machine GitHub réelle, dans la visibilité actuelle du dépôt (X2).
3. En déduire les budgets des jobs `rust` et `front`, le plafond de l'exception à cache froid et la forme du workflow de réchauffage du cache.
4. Surveiller le crédit de minutes : l'essai se limite aux exécutions nécessaires (V3).
5. Écrire la partie GitHub de `scripts/clean.sh` et son témoin.
6. Décider. Valeur par défaut si la mesure dépasse : exception écrite à cache froid, et allègement des jobs plutôt qu'une machine payante (X7).

## 4. Essais de la vague 2

### E1. Moteur de rendu

| Champ | Contenu |
|---|---|
| Objectif | Choisir entre CesiumJS, une scène plane three.js ou Giro3D, et MapLibre avec deck.gl |
| Agent proposé | Par défaut ; Exécution (Sonnet) pilote le banc |
| Dépend de | V (champ réel avec un front mouillé), E0 |
| Fichiers | Décision « moteur de rendu » dans `docs/architecture/adr/` |
| Sert | technique |
| Preuve | Fichiers de temps écrits par le banc : temps par image (médiane, 95e centile, pire cas) sur un trajet de caméra et une animation scriptés, délai du premier affichage, mémoire, moteur de rendu réellement utilisé ; trois passes, candidats en tours alternés |
| Nettoyage | Processus de navigateur lancés par le banc, profils de navigateur temporaires, constructions de l'enveloppe de bureau |

Étapes :

1. Écrire le banc : une page qui déroule seule son scénario et enregistre ses temps dans un fichier.
2. Premier tour : les trois candidats dans Google Chrome piloté par programme, sur le champ du fil vertical. L'état d'alimentation de la machine est relevé avec chaque passe, et une passe faite sur batterie est écartée.
3. Vérifier l'accélération : la page enregistre le moteur de rendu réellement utilisé, et une mesure faite en rendu logiciel est écartée. Si le navigateur piloté sans fenêtre n'obtient pas la carte graphique, le banc tourne dans une fenêtre de la session graphique de la machine. Si cela échoue aussi, le choix se fait sur les critères fonctionnels, et la limite est écrite dans la décision.
4. Second tour : les deux finalistes dans l'enveloppe de bureau sous Linux. Sous Windows, sur une machine GitHub : construction, installation et image correcte seulement. Les minutes Windows comptent davantage sur un dépôt privé : elles entrent dans la surveillance du crédit (V3).
5. Critères fonctionnels, vérifiés par capture : clic sur une cellule vers une courbe, tracé d'une coupe, bord entre mouillé et sec, scène locale sans géoréférencement, fonctionnement sans service externe (V18).
6. Décider, et écrire ce qui reste non mesuré : la fluidité sous Windows, tant qu'aucune machine Windows à carte graphique n'est accessible aux agents.

### E5. Portabilité du binaire

| Champ | Contenu |
|---|---|
| Objectif | Savoir si un binaire statique tient la performance sur un autre système |
| Agent proposé | Par défaut |
| Dépend de | V |
| Fichiers | Décision « binaire statique » dans `docs/architecture/adr/` |
| Sert | technique |
| Preuve | Débit comparé entre la construction ordinaire et la construction statique du prototype, sur la machine de référence et dans un conteneur d'une autre distribution, avec et sans allocateur de rechange ; trois passes |
| Nettoyage | Conteneurs et images de l'essai, étiquetés |

Étapes :

1. Construire le prototype du fil vertical en binaire statique.
2. Mesurer son débit sur la machine de référence et dans un conteneur étiqueté d'une autre distribution.
3. Décider du mode de construction des binaires de campagne et d'installation.

### E6. Bibliothèque de courbes

| Champ | Contenu |
|---|---|
| Objectif | Choisir la bibliothèque de courbes pour des séries denses synchronisées avec la carte |
| Agent proposé | Par défaut ; l'essai se fait dans la maquette interactive du lot R-D3 ([r0-produit.md](r0-produit.md)) |
| Dépend de | R-D3 (maquette interactive), V |
| Fichiers | Décision « bibliothèque de courbes » dans `docs/architecture/adr/` |
| Sert | technique |
| Preuve | Temps de tracé et de mise à jour mesurés par la page sur les séries du fil vertical, pour chaque candidat ; synchronisation dans les deux sens vérifiée par un scénario scripté |
| Nettoyage | Commun |

Étapes :

1. Brancher les candidats dans la maquette interactive, sur les mêmes séries.
2. Mesurer le tracé, le survol et la synchronisation avec le temps de la carte.
3. Décider.

## 5. Preuves attendues à la porte R0

Une décision d'architecture par essai, fusionnée, avec la ligne de relecture du contradicteur et ses mesures conservées. Un essai qui n'a pas conclu à l'échéance est clos par la valeur par défaut, et la décision le dit. Le lot R-SYN reporte les choix dans les plans de [D0](d0.md), [D1](d1.md) et [D2](d2.md).

## 6. Risques propres aux essais

| Risque | Parade |
|---|---|
| Un essai déborde ses deux jours | Valeur par défaut écrite dans chaque essai |
| Le banc de visualisation mesure un rendu logiciel | Moteur de rendu enregistré par la page, mesure écartée, repli sur les critères fonctionnels |
| La fluidité sous Windows n'est pas mesurée | Limite écrite dans la décision, reprise dans les limites de l'alpha |
| L'essai de CI consomme le crédit de minutes | Nombre d'exécutions borné, signalement par le pilote |
| Un prototype d'essai est gardé et devient du produit | Rangé hors du dépôt, détruit au nettoyage de phase |

Le nettoyage de fin de phase et la clôture sont ceux de [r0.md](r0.md), sections 12 et 13.
