# R0 : produit, maquettes et missions d'usage

| Élément | Valeur |
|---|---|
| Phase | R0, consolidation : fil R-D |
| État du plan | `actif` |
| Date | 29 décembre 2026 |
| Plafond | Celui des deux vagues de R0. Trois itérations de revue au plus par vague |
| Plan principal | [r0.md](r0.md) : but, conditions d'entrée, vagues, porte, nettoyage de phase et clôture |
| Sources | Dossier de conception, version 1.0 : plan de réalisation (fil produit et maquettes), règles du dépôt (README, tests d'usage, revue des maquettes). Conventions : [conventions.md](conventions.md), résumées par le [guide](README.md). Numéros T, V, X, O : [decisions.md](decisions.md) |

## 1. But

Compléter la référence du produit, écrire les parcours de référence, puis les personas et les missions d'usage avec leurs seuils, maquetter le studio, et écrire le `README.md` complet. Les agents produisent les maquettes et les passent en revue (T6). Le porteur du projet y participe quand il le souhaite : le travail ne l'attend jamais.

## 2. Périmètre et hors périmètre

| Dans ce fil | Hors de ce fil |
|---|---|
| `docs/PRODUCT.md` complété : détaillé jusqu'à D2 ; au-delà, une ligne `à l'étude` par capacité, sans détail | Tout écran de production : il arrive en [D2](d2.md) |
| Parcours de référence et principes d'interface | Le lanceur des testeurs et le calcul des mesures du profil `usage` : [D2](d2.md) |
| Maquettes navigables du studio, dans `docs/design/` | Le choix du moteur de rendu, du cadre d'interface et de la bibliothèque de courbes : essais E1, E0 et E6 de [r0-essais.md](r0-essais.md) |
| Personas, missions d'usage et seuils, écrits avant tout écran | Toute décision à la place de l'utilisateur dans les maquettes : rien n'est prérempli sans le dire |
| `README.md` complet, liste des termes contrôlée, lecture par des agents sans contexte | Une séance obligatoire avec une personne : aucune n'est prévue |

Tous les lots sont « technique » au sens de la livraison : ils préparent les lignes `prévu` du studio dans `docs/PRODUCT.md` (domaines 4.1, 4.5, 4.6, 4.7, 4.11 et 4.12) sans en livrer aucune.

## 3. Ce que les maquettes couvrent

1. Accueil et exemples.
2. Import du terrain et provenance.
3. Contrôle avant calcul.
4. Choix de la cible et file des calculs.
5. Résultats : carte, curseur temporel, courbes synchronisées, coupe et profil en long.
6. Comparaison de deux variantes.
7. Affichage de la qualité et des limites.
8. Scène 3D locale, même sommaire.
9. Mode 2D léger.

Chaque écran est dessiné dans tous ses états : vide, chargement, partiel, échec, non convergé, hors ligne. Chaque écran porte des volumes réels (nombre de cellules, de pas de temps, de sondes, de calculs simultanés) et renvoie à une ligne de `docs/PRODUCT.md` et à un parcours. Les points 4, 8 et 9 touchent des lignes `à l'étude` : ils sont maquettés pour instruire, pas pour engager, et leur statut est décidé à la porte R0 (question Q1 de `docs/PRODUCT.md`).

## 4. Lots

| Lot | Titre | Vague | Dépend de |
|---|---|---|---|
| R-D1 | Référence du produit, parcours et structure des écrans | 1 | S0 |
| R-D2 | Personas, missions d'usage et `README.md` complet | 1 et 2 | R-D1 |
| R-D3 | Maquettes détaillées, maquette interactive et revue | 2 | R-D1, R-D2, V |

### R-D1. Référence du produit, parcours et structure des écrans

| Champ | Contenu |
|---|---|
| Objectif | Fixer ce que le studio doit permettre, avant de dessiner le détail |
| Agent proposé | Produit et interface (Opus) ; relecteurs de deux fournisseurs pour la revue |
| Dépend de | S0 |
| Fichiers | `docs/PRODUCT.md`, `docs/design/principles.md`, `docs/design/journeys.md`, `docs/design/mockups/` (pages navigables, première structure), `scripts/check_docs.py` |
| Sert | technique |
| Preuve | `scripts/check_docs.py` : la table de la référence du produit est valide, et chaque page de maquette renvoie à une ligne existante et à un parcours ; témoin : une page sans renvoi fait échouer le contrôle. Constats de la première revue, classés, sans constat bloquant ouvert |
| Nettoyage | Commun ; captures de revue non conservées |

Étapes :

1. Compléter `docs/PRODUCT.md` à partir de la copie du dépôt, qui fait foi : une ligne par fonctionnalité, écrite pour l'utilisateur, sans nom de technologie tant que le choix est ouvert. Une idée nouvelle entre au statut `à l'étude`.
2. Écrire les parcours de référence dans `docs/design/journeys.md` : le parcours de dix minutes (ouvrir un exemple, lancer un calcul, lire une courbe, comparer deux variantes) et les parcours d'ingénieur.
3. Écrire les principes d'interface dans `docs/design/principles.md`, dont la règle produit : l'outil ne décide pas à la place de l'ingénieur, les valeurs par défaut sont justifiées et visibles, l'aide vient sur demande.
4. Dessiner la structure des écrans en pages navigables, sans étape de construction : elles s'ouvrent directement dans un navigateur. Leurs fichiers HTML, CSS et JavaScript sont du code : la limite de 500 lignes y est bloquante. L'index de `docs/` exige d'atteindre les fichiers Markdown et la page d'entrée des maquettes, pas chaque page.
5. Ajouter à `scripts/check_docs.py` le contrôle des renvois des maquettes, avec son témoin.
6. Passer la revue de la vague 1 (section 5), trois itérations au plus.

### R-D2. Personas, missions d'usage et `README.md` complet

| Champ | Contenu |
|---|---|
| Objectif | Écrire, avant tout écran, ce sur quoi l'interface et le `README.md` seront jugés |
| Agent proposé | Produit et interface (Opus), qui ne teste pas ; Contradicteur pour le challenge des seuils ; Exécution (Sonnet) pour lancer les lecteurs ; lecteurs naïfs en sessions neuves |
| Dépend de | R-D1 |
| Fichiers | `validation/usage/personas/`, `validation/usage/missions/<id>.toml`, `validation/usage/readme/` (grille de lecture, liste des termes à définir), `README.md`, `scripts/check_docs.py`, `validation/reports/gates/r0/` (rapport de lecture). Hors dépôt : missions de réserve |
| Sert | technique |
| Preuve | Rapport de lecture du `README.md` produit par l'agent d'exécution : pour chaque lecteur, réponses comparées à la grille. Seuils : aucun contresens, huit réponses justes sur dix pour chaque lecteur, aucun terme de la liste contrôlée sans définition. Contrôle des termes et de la longueur des phrases par `scripts/check_docs.py`, avec son témoin |
| Nettoyage | Sessions et traces des lecteurs : celles de la porte sont conservées, les autres supprimées |

Étapes :

1. Écrire les trois personas des tests d'usage, à partir des six personas de conception de `docs/design/personas.md` : l'ingénieur d'études hydrauliques (il connaît le métier, pas l'outil), l'ingénieur de sûreté pressé (il veut un résultat et sa preuve), le curieux arrivé par le `README.md`.
2. Écrire les missions, chacune en donnée : persona, point de départ, tâche dite avec les mots du métier et jamais avec ceux de l'écran, questions de lecture du résultat, critère de réussite vérifié par programme, chemin de référence, budget d'actions et de temps. Cinq missions types : parcours de dix minutes à partir du seul `README.md`, lire un résultat, comparer deux variantes, juger la qualité d'un calcul non convergé, reprendre après une erreur.
3. Fixer les seuils avant qu'aucun écran soit codé, selon les classes de `docs/testing.md` (réussite et lecture juste non négociables sur le parcours de référence, le reste pré-enregistré). Le contradicteur les challenge. Ils ne changent ensuite qu'à une porte de phase.
4. Tenir un tiers des missions en réserve hors du dépôt, sous `usage-reserve/` dans le dossier de conception ([conventions.md](conventions.md), section 9), jusqu'à la porte de D2 : l'interface ne doit pas être ajustée aux missions. Le nettoyage ne touche jamais à ce dossier.
5. Écrire la grille de lecture du `README.md` avant sa lecture : idées attendues, dix questions et leurs réponses.
6. Écrire le `README.md` complet (150 lignes au plus), selon la structure et les règles de `docs/README.md`, et tenir la liste des termes à définir.
7. Faire lire le `README.md` par trois sessions neuves, deux fournisseurs différents et un petit modèle, qui ne reçoivent que ce fichier. Chaque lecteur est lancé par la commande de session isolée relevée en S0 et écrite dans `docs/testing.md`. Un agent juge, distinct de l'auteur, compare à la grille. Corriger et relire avec des sessions neuves jusqu'aux seuils.

### R-D3. Maquettes détaillées, maquette interactive et revue

| Champ | Contenu |
|---|---|
| Objectif | Dessiner le studio en détail, avec des volumes réels et tous les états, et le passer en revue sans personne |
| Agent proposé | Produit et interface (Opus) ; deux relecteurs de deux fournisseurs, distincts de l'auteur ; testeurs d'usage pour le premier clic ; Exécution (Sonnet) pour les mesures par outil |
| Dépend de | R-D1, R-D2, V (champ réel) |
| Fichiers | `docs/design/mockups/`, `docs/design/principles.md`, `.linelimit-allow` (extrait de champ, donnée), `validation/reports/gates/r0/` (rapport de revue) |
| Sert | technique |
| Preuve | Rapport de revue produit par l'agent d'exécution : conformité des renvois (script), mesures par outil (contrastes, taille des cibles, tenue à plusieurs tailles de fenêtre), résultat du premier clic par mission comparé à la zone attendue, constats des deux relecteurs classés. Revue close : aucun constat bloquant |
| Nettoyage | Captures et traces non conservées, processus de navigateur ; celles de la dernière itération sont gardées comme preuve de la porte |

Étapes :

1. Détailler le studio pour les neuf points de la section 3, avec tous les états et des volumes réels.
2. Construire la maquette interactive : une page de plus, nourrie par un extrait réduit du champ du fil vertical. Elle affiche le champ avec le candidat de rendu en tête de l'essai E1 au moment où elle commence, sans attendre sa conclusion, et sert de banc à l'essai E6.
3. Vérifier la conformité : chaque écran renvoie à une ligne de `docs/PRODUCT.md` et à un parcours, tous les états sont dessinés, rien n'est prérempli sans le dire.
4. Faire la critique sur captures, par deux agents de deux fournisseurs, un persona par relecteur, selon une grille fixe : repérage, vocabulaire du métier, retour d'état, prévention des erreurs, lisibilité de la qualité et des limites.
5. Faire le test du premier clic : pour chaque mission, des testeurs d'usage en session neuve et isolée, qui ne reçoivent que des captures, disent où ils cliqueraient d'abord sur la maquette.
6. Mesurer par outil les contrastes, la taille des cibles et la tenue à plusieurs tailles de fenêtre.
7. Itérer, trois fois au plus dans la vague. La revue est close quand il ne reste aucun constat bloquant ; les constats non traités sont listés dans le rapport et repris dans la clôture de R0.

## 5. Revue des maquettes par des agents

| Moyen | Ce qu'il vérifie | Qui |
|---|---|---|
| Conformité | Renvois vers `docs/PRODUCT.md` et vers un parcours, états dessinés, rien de prérempli sans le dire | Script pour les renvois, agent relecteur pour le reste |
| Critique sur captures | La grille fixe de l'étape 4 de R-D3 | Deux agents de deux fournisseurs, distincts de l'auteur |
| Premier clic | Pour chaque mission, le premier clic comparé à la zone attendue | Testeurs d'usage, sur la maquette |
| Mesures par outil | Contrastes, taille des cibles, tenue à plusieurs tailles de fenêtre | Programme |

Participation du porteur : les maquettes sont des pages qu'il peut ouvrir et commenter à tout moment. Ses remarques entrent en tête de l'itération suivante. Une remarque tardive coûte un lot de reprise, pas un retour en arrière.

## 6. Preuves attendues à la porte R0

1. La revue des maquettes est close sans constat bloquant, et son rapport est conservé.
2. Le `README.md` a été lu par des agents sans contexte, et les seuils sont atteints.
3. La liste des termes à définir est contrôlée par script.
4. Les personas, les missions et leurs seuils sont écrits, challengés par le contradicteur, et un tiers des missions est en réserve hors du dépôt.
5. `docs/PRODUCT.md` est complété, et son contrôle passe.

## 7. Ce que ces revues ne prouvent pas

Un modèle connaît le vocabulaire de l'hydraulique : il comprend des mots qu'un lecteur ordinaire ne comprendrait pas. Le contrôle des termes par script reste donc le premier filet. Ces revues ne prouvent ni qu'un ingénieur trouvera l'outil agréable, ni l'esthétique, ni les angles morts communs à tous les modèles. Elles prouvent un plancher : les libellés se comprennent seuls, aucun état ne laisse sans issue, le premier geste est trouvé. Le détail est dans `docs/testing.md`.

## 8. Risques propres à ce fil

| Risque | Parade |
|---|---|
| Le catalogue enfle pendant qu'on le complète | Détail jusqu'à D2 seulement ; au-delà une ligne `à l'étude` par capacité ; un agent ne crée que des lignes `à l'étude` |
| L'interface est ajustée aux missions | Missions écrites par l'agent produit, un tiers en réserve hors du dépôt, le développeur ne modifie aucune mission |
| Les relecteurs partagent les mêmes angles morts | Deux fournisseurs, un petit modèle, mesures par outil |
| La revue ne converge pas | Trois itérations au plus par vague ; constats non traités listés |
| La maquette interactive attend l'essai de rendu | Elle part avec le candidat en tête et ne bloque sur aucune conclusion |

Le nettoyage de fin de phase et la clôture sont ceux de [r0.md](r0.md), sections 12 et 13.
