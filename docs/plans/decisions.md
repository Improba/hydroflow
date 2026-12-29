# Décisions, valeurs par défaut et points ouverts

> État au 29 décembre 2026. Fichier frère de la [feuille de route](README.md) : les plans y renvoient par numéro (T, V, X, O).
> La répartition des rôles et des modèles n'est pas dans ce fichier : c'est une proposition par défaut, écrite dans [conventions.md](conventions.md), section 5.4, et le porteur décide des agents qu'il lance.
> Aucune ligne de ce fichier ne bloque le travail des agents. Pour changer une valeur par défaut, le porteur du projet le dit à l'agent pilote : le changement prend effet au lot suivant, et le pilote met ce fichier à jour dans une PR.
> Une valeur fixée par un essai est écrite dans une décision d'architecture (`docs/architecture/adr/`) ; la ligne O correspondante y renvoie alors.

## 1. Décisions prises (T)

| N° | Décision | Où elle s'applique |
|---|---|---|
| T1 | Aucun humain dans la boucle de développement : ni relecture, ni essai, ni approbation. Les tests sont faits par des agents, tests d'usage compris | Portes tenues par des programmes et des agents aux rôles séparés ([conventions.md](conventions.md), section 3) |
| T2 | Pas de relecteur scientifique humain | Quatre moyens de vérification et trois garde-fous ([r0.md](r0.md), section 5) |
| T3 | Un plan d'implémentation par phase dans `docs/plans/`, pour toutes les phases | Ce dossier |
| T4 | La référence du produit vit dans `docs/PRODUCT.md` | Copiée en S0 ; ensuite la copie du dépôt fait foi |
| T5 | Nettoyage régulier de l'espace de travail | [conventions.md](conventions.md), section 6 |
| T6 | Les maquettes sont produites et passées en revue par des agents. Le porteur y participe quand il le souhaite, le travail ne l'attend jamais | [r0-produit.md](r0-produit.md) |
| T7 | Langue des documents du dépôt : le français | Fixée au premier commit (détail : V1) |
| T8 | Limite de 500 lignes : bloquante pour le code, les tests et les scripts ; simple repère pour les documents | Contrôle livré en S0 |

Le seul geste qui revient par nature au porteur est de lancer l'exécution des plans.

## 2. Valeurs par défaut en vigueur (V)

| N° | Sujet | Valeur par défaut | Pourquoi | Coût d'un changement tardif |
|---|---|---|---|---|
| V1 | Détail de la langue | Identifiants du code, noms de commandes, de champs et de schémas en anglais. Documentation, commentaires, messages de commit et messages affichés en français. Une seule version, sans copie traduite | L'anglais est la convention des outils et des bibliothèques ; le français est la langue des lecteurs du dépôt | Élevé après D0 |
| V2 | Boîtes de temps | S0 : une journée. R0 : deux vagues d'une semaine, puis trois jours de synthèse. Phases suivantes : fixées dans leur plan. Ce sont des plafonds | Sans plafond, une phase de recherche n'a pas de fin | Nul |
| V3 | Dépenses | Aucune dépense nouvelle : ni machine payante, ni service payant, ni certificat. Le pilote signale l'approche du crédit de minutes de CI et allège les déclenchements plutôt que de le dépasser | Une dépense engage la société (X7) | Nul |
| V4 | Second fournisseur de modèles | Codex s'il est utilisable sur la machine de référence, sinon Gemini, avec les accès déjà en place. S0 vérifie qu'un agent peut réellement les appeler. Sans second fournisseur : mention « non disponible » sur chaque point concerné, et signalement | Deux agents du même modèle partagent leurs erreurs ; sans relecteur humain, c'est la parade principale | Faible |
| V5 | Machine de référence | Le poste du porteur (22 fils, 62 Go, carte NVIDIA RTX 4070 portable), une validation longue à la fois, en priorité basse. Pas de machine Windows : la fluidité sous Windows n'est pas mesurée | C'est la seule machine accessible aux agents | Faible : les mesures se lisent en tendance |
| V6 | Identité GitHub des agents | L'identité déjà en place sur la machine. L'accord du contradicteur est une ligne tracée dans la PR, pas un verrou de GitHub | Créer un compte ou une application revient au porteur (X10) | Faible |
| V7 | Dossier de conception | Il reste sur la machine de référence, hors du dépôt. Ce dont les agents ont besoin est copié dans le dépôt, sans nom de personne ni de prospect | Il contient de la prospection : l'envoyer en ligne revient au porteur (X11) | Nul. Risque assumé : pas de sauvegarde hors de la machine |
| V8 | Orientation du démonstrateur 1 | Onde de rupture et inondation à l'aval d'un ouvrage, sur le relief actuel de la vallée du Reyran, en données ouvertes, présentée comme un exercice. Repli sur une crue fluviale si le fil données conclut que le site ne convient pas | Elle parle à la sûreté des ouvrages ; l'absence de bathymétrie pèse moins dans une vallée à sec | Moyen avant D2, élevé après |
| V9 | Porte de validation des fusions | Profil `smoke` dans la CI à chaque PR. Profil `standard` (45 minutes) une fois par jour sur la machine de référence, quand le moteur a changé | Deux niveaux de vérification, pas une porte de 45 minutes à chaque PR | Faible |
| V10 | CI à cache froid | Exception écrite et workflow de réchauffage du cache, calés sur l'essai E7 | Elle ne coûte rien ; les deux autres options demandent une dépense ou une machine à tenir en service | Faible |
| V11 | Passage d'une fonctionnalité à `prévu` | Les lignes `prévu` de la référence copiée en S0 (jusqu'à D2) sont en vigueur. Ensuite, à chaque porte de phase, pour les seules capacités inscrites au périmètre de la phase dans son plan. Une idée nouvelle d'un agent reste `à l'étude` et figure dans la clôture ; `écarté` reste au porteur | Garder le frein contre la dérive, sans attendre personne | Faible |
| V12 | Début de D0 | Après la porte R0 | R0 se clôt dès que ses preuves sont réunies ; démarrer D0 plus tôt gagnerait peu et ferait retoucher les contrats | Nul |
| V13 | Ordre après le démonstrateur 1 | D5, D3, D6, D4a, puis D4b en essai de recherche borné ; C1 en parallèle de D2. La carte graphique (D5) passe avant le 1D (D3) : décision du porteur du 29 décembre 2026, d'après le cap de `docs/PRODUCT.md` (section 1.5) | D'abord ce que le moteur prouvé permet de vérifier, puis une alpha, puis la nouvelle classe numérique | Faible avant l'entrée de chaque phase |
| V14 | Maillage après D1 | Grille uniforme, jusqu'à mesure contraire. Rouvert par un essai si le démonstrateur se révèle infaisable | Simplicité, déterminisme, portage sur carte graphique | Élevé |
| V15 | Preuve formelle (Lean) | Essai non lancé. La positivité est couverte par des cas non négociables. Un essai borné de trois jours reste possible sur demande | La positivité est couverte par des cas non négociables | Nul |
| V16 | Cluster de calcul | C1 se prouve sur un Slurm local en conteneur. L'essai sur un cluster réel est noté « non fait » | Demander un accès engage la société (X8) | Faible |
| V17 | Signature des installateurs | Installateurs non signés, limite écrite dans la documentation | Un certificat est une dépense et une démarche au nom de la société (X7) | Faible |
| V18 | Terrain et imagerie de la scène | Sources ouvertes ou données de l'étude. Aucune dépendance à une offre payante, Cesium ion compris | Dépense réservée (X7) | Moyen si CesiumJS est retenu |

## 3. Réservé au porteur du projet (X)

Ces décisions engagent la société vers l'extérieur. Aucun agent ne les prend. Aucune ne bloque le développement.

| N° | Décision | En attendant | Ce qui en dépend |
|---|---|---|---|
| X1 | Licence du produit | Aucune licence d'utilisation accordée dans le dépôt. Aucun fichier tiers à copyleft (les cas TELEMAC sont sous GPL v3, SWASHES sous CeCILL-V2). Dépendances à licence permissive seulement, contrôlées par le job `hygiene` | Toute diffusion |
| X2 | Dépôt privé ou public | Le dépôt garde sa visibilité actuelle ; les agents ne la changent pas | Budgets de CI, mesurés par l'essai E7 dans l'état actuel |
| X3 | Nom public | « HydroFlow » est un nom de travail, déjà pris dans l'écosystème Rust et voisin de produits du métier. Rien n'est publié sous ce nom. Identifiants neutres | Recherche de marque avant toute démonstration externe |
| X4 | Contact avec un industriel, et toute démonstration externe | Les agents préparent le démonstrateur et ses preuves | Aucune phase |
| X5 | Publication de résultats ou de chiffres hors de la société | Chaque rapport dit que la vérification et les tests d'usage ont été faits par des agents, et par quels moyens | Communication, dossiers de calculateurs |
| X6 | Remise de l'alpha à un utilisateur réel | D6 produit une alpha installable, testée par des agents | Premier retour d'un utilisateur, qui entrerait comme de nouveaux cas et de nouvelles missions |
| X7 | Toute dépense nouvelle : machine de CI payante, offre Cesium ion, certificat de signature, machine Windows | Valeurs V3, V10, V17 et V18 | Fluidité sous Windows mesurée, installateurs signés |
| X8 | Demande d'accès à un cluster | V16 | Essai sur un cluster réel |
| X9 | Avis juridique : titularité du code écrit par des agents, règle de salle blanche | La règle de salle blanche s'applique dès le premier commit | À demander avant toute diffusion, pas avant |
| X10 | Identité GitHub dédiée aux agents (compte ou application) | V6 | Elle transformerait l'accord du contradicteur en verrou |
| X11 | Envoi du dossier de conception vers un dépôt privé en ligne | V7 | Sauvegarde hors de la machine |
| X12 | Données d'un client fournies aux agents | Données publiques sous licence ouverte seulement | Études sur des ouvrages réels |

## 4. Points ouverts qui ne bloquent rien (O)

Ils sont tranchés par des agents, sur essai ou sur mesure, par une décision d'architecture courte que relit le contradicteur. Le porteur en est informé par la clôture de phase et peut revenir dessus.

| N° | Question | Qui tranche, quand | Sur quoi | Lot |
|---|---|---|---|---|
| O1 | Schéma 2D retenu | Fil science et contradicteur, porte R0 | Décision d'architecture du fil R-A | R-A1 de [r0.md](r0.md) |
| O2 | Site du démonstrateur | Agent de synthèse, porte R0 | Note « sites candidats » : mailles, pas de temps, heures de calcul, droits sur les données | R-C2 et R-SYN de [r0.md](r0.md) |
| O3 | Moteur de rendu | Agent d'architecture, porte R0 | Essai E1 ; limite connue : la fluidité sous Windows n'est pas mesurée | E1 de [r0-essais.md](r0-essais.md) |
| O4 | Cadre d'interface : React, ou réemploi du front Vue de GazFlow | Agent d'architecture, porte R0 | Essai E0 | E0 de [r0-essais.md](r0-essais.md) |
| O5 | Format des champs, contrats, lecture des rasters | Agent d'architecture, vague 1 de R0 | Essais E2, E3 et E4 | [r0-essais.md](r0-essais.md) |
| O6 | Budgets de CI et plafond de l'exception à cache froid | Agent d'architecture, vague 1 de R0 | Essai E7 | Tranché : [budgets de CI](../architecture/adr/budgets-ci.md) |
| O7 | Code tiers servant d'oracle, et sa licence | Fil validation, vague 2 de R0 | Sa qualification sur un cas publié par ses auteurs | R-B3 de [r0.md](r0.md) |
| O8 | Ordre 2 du solveur | Pilote, troisième temps de D1 | Essai erreur contre coût | D1-10 de [d1.md](d1.md) |
| O9 | Stratégie GPU : bibliothèque, simple précision | Agent d'architecture, entrée de D5 | Essai borné, comparé au moteur CPU | [d5.md](d5.md) |
| O10 | Charge et rythme de D0 à D2 | Pilote, porte R0 | Découpage en lots, débit mesuré par le fil vertical | R-SYN de [r0.md](r0.md) |
