# Guide d'implémentation

> État au 29 décembre 2026. Ce guide est la feuille de route du projet : il dit dans quel ordre le projet se réalise, phase par phase, et selon quelles règles. Il se lit d'une traite : qui s'arrête ici a compris tout le déroulé. Le détail de chaque phase est dans son plan.
> Ce guide résume. Les règles sont dans [conventions.md](conventions.md), qui fait foi : ses sections 3 à 9 portent les mêmes numéros qu'ici, et en cas d'écart c'est lui qui a raison. Pour mettre les agents au travail et reprendre après une interruption : [lancement.md](lancement.md). Pour savoir où en est le travail : [etat.md](etat.md).
> Les plans disent quoi faire, dans quel ordre et quoi prouver. Ils n'imposent ni qui le fait ni comment les agents sont lancés : le porteur du projet en décide à chaque lancement.
> Il ne décrit pas le produit : la référence du produit est `docs/PRODUCT.md`. En cas de contradiction, l'ordre est : `docs/PRODUCT.md`, puis les décisions d'architecture (`docs/architecture/adr/`), puis le plan de la phase.
> Source : le dossier de conception du projet, version 1.0 du 29 décembre 2026, qui reste hors du dépôt. La phase d'étude (R0) reste à faire : ce qui dépend de ses résultats est écrit « ouvert », avec l'endroit et le moment où ce sera fixé. Une valeur par défaut de la conception est citée comme valeur par défaut, jamais comme un acquis.

## 1. Le déroulé en une page

```text
S0  Socle du dépôt            règles, référence du produit, contrôles, nettoyage
        |
R0  Consolidation             vague 1 : fil vertical jetable, science, accès aux données,
    (deux vagues)                       essais d'outillage, premières maquettes
                              vague 2 : corpus et seuils, essai de visualisation, sites, maquettes
                              puis synthèse : dossier de décision
        |  == porte R0 : les choix ouverts reçoivent leur valeur ==
        |
D0  Fondations                contrats, dossier de calcul, CLI, API, MCP local, cas factice
D1  Solveur 2D                noyau prouvé cas par cas
D2  Studio et première étude  terrain réel, interface, comparaison de variantes
        |  == démonstrateur 1 : parcours complet, testé par des agents ==
C1  Campagnes                 dès D1 close, en parallèle de D2
        |
    Ordre par défaut de la suite (V13) :
D5  passage à l'échelle  ->  D3  1D et emboîtement  ->  D6  alpha intégrée
D4a modèle non hydrostatique (après D6)      D4b CFD 3D : essai de recherche borné (après D4a)
```

**Le cap du produit.** `docs/PRODUCT.md` (section 1.5) dit jusqu'où le produit doit aller : une vallée réelle calculée au pas des données de terrain, sur sa propre machine, à la vitesse des meilleurs codes publiés, avec une preuve rejouable. Ce cap commence par la vitesse : après le démonstrateur 1, la carte graphique (D5) passe donc avant le 1D (D3), sur décision du porteur du 29 décembre 2026 (V13). Les esquisses des phases lointaines ne sont pas détaillées davantage : elles seront affermies à leur entrée.

| Plans | État | Niveau de détail | Affermi quand, par qui |
|---|---|---|---|
| [s0.md](archive/s0.md) | `clos` | Phase close le 29 décembre 2026, section « Clôture » remplie | Sans objet |
| [r0.md](r0.md), [r0-essais.md](r0-essais.md), [r0-produit.md](r0-produit.md) | `actif` | Lots en cours d'exécution depuis le 29 décembre 2026 | Sans objet |
| [d0.md](d0.md), [d1.md](d1.md), [d2.md](d2.md) | `prêt, à affermir à la porte R0` | Lots détaillés, écrits sur les valeurs par défaut de la conception ; paramètres ouverts nommés | À la porte R0, par l'agent de synthèse de R0, relu par le contradicteur |
| [c1.md](c1.md), [d3.md](d3.md), [d5.md](d5.md), [d6.md](d6.md), [d4a.md](d4a.md), [d4b.md](d4b.md) | `esquisse` | But, périmètre, entrée, passage, lots pressentis, risques ; tout le détail est ouvert | À l'entrée de la phase, par le pilote, relu par le contradicteur |

Les décisions prises (T), les valeurs par défaut (V), les décisions réservées au porteur du projet (X) et les points tranchés par essai (O) sont dans [decisions.md](decisions.md). Un plan clos part dans `archive/`.

Durées : S0 a une journée, R0 deux vagues d'une semaine puis trois jours de synthèse, chaque essai technique deux jours (V2). Ce sont des plafonds : une phase se clôt dès que ses preuves sont réunies. Les plafonds et la charge des phases suivantes sont ouverts : le pilote les fixe à la porte R0 pour D0 à D2, d'après le débit mesuré (O10), et à l'entrée de chaque phase ensuite.

## 2. Phase par phase

### S0. Socle du dépôt ([plan clos](archive/s0.md))

| | |
|---|---|
| But | Poser les règles pendant que le dépôt est vide |
| Contenu | D'abord le relevé des accès (API de GitHub, second fournisseur de modèles, Docker, autorisations). Puis `README.md` et `AGENTS.md` ; contrôle de `docs/PRODUCT.md`, déjà enregistré ; index de `docs/` ; `docs/testing.md` ; contrôle de longueur des fichiers, des liens et de l'index ; job `hygiene` de la CI ; `scripts/clean.sh` ; étiquette du projet |
| Entrée | Le porteur lance l'exécution, après avoir réglé les autorisations des sessions. Le dépôt contient un premier commit : la référence du produit et ces plans. S0 tourne sur la machine où se trouve le dossier de conception |
| Passage | Un fichier de code de 501 lignes fait échouer la CI. Un lien cassé dans `docs/` fait échouer la CI. `scripts/clean.sh` liste sans supprimer et laisse en place un objet sans étiquette du projet. La disponibilité du second fournisseur est relevée |
| Ouvert | Rien |

### R0. Consolidation ([plan](r0.md), [essais](r0-essais.md), [produit](r0-produit.md))

| | |
|---|---|
| But | Fixer le périmètre, prouver les choix par essai, préparer le corpus et ses seuils, passer les maquettes en revue. Aucun développement du produit : seulement des prototypes jetables, hors du dépôt |
| Contenu | Un fil vertical jetable qui mesure le débit réel d'un noyau 2D. La science : schéma 2D confirmé, fiches de modèle, limites. La validation : corpus, références, seuils figés avant tout moteur, code tiers servant d'oracle. Les données : accès qualifiés, sites candidats chiffrés. Huit essais techniques bornés. Le produit : parcours, maquettes, missions d'usage, `README.md` complet. Une synthèse, qui tranche |
| Entrée | S0 close |
| Passage | Chaque fil a sa preuve : mesures du fil vertical ; affirmations sourcées ; douze contrôles de CI et une liste locale prêts, seuils figés ; sources et sites chiffrés ; une décision d'architecture par essai ; revue des maquettes close sans constat bloquant ; `README.md` lu par des agents sans contexte. Les plans de D0 à D2 sont affermis |
| Ouvert | C'est R0 qui ferme les points O1 à O7 et O10 de [decisions.md](decisions.md). À l'échéance, on tranche avec l'acquis et les valeurs par défaut |

### D0. Fondations ([plan](d0.md))

| | |
|---|---|
| But | Le même cas factice s'exécute par la CLI et par l'API, et laisse une archive rejouable |
| Contenu | Cinq crates au départ (modèle, moteur factice, stockage, cas d'usage, CLI), puis MCP local et serveur, en couches fines. Exécution par sous-processus. Jobs `rust` et `front` de la CI. Aucune physique |
| Entrée | Porte R0 passée (V12) |
| Passage | `validate`, `run`, `inspect` et `compare` fonctionnent sur le cas factice. Entre la CLI et l'API, les empreintes des champs et de l'étude résolue sont égales, et les manifestes sont égaux hors d'une liste fermée de champs. La CI tient son budget. Guide de la CLI, contrats et vue d'ensemble de l'architecture livrés |
| Ouvert | Format des champs, chaîne de contrats, budgets de CI, cadre d'interface : fixés à la porte R0 par les décisions des essais E3, E4, E7 et E0. Charge des lots : porte R0 (O10) |

### D1. Solveur 2D ([plan](d1.md))

| | |
|---|---|
| But | Un noyau 2D minimal, contrôlable, dont chaque propriété est prouvée par un cas |
| Contenu | Trois temps : le schéma retenu à l'ordre 1 sur un seul fil (conditions aux limites, sec et mouillé, frottement, points de reprise) ; le parallélisme par fils, avec identité des résultats ; l'ordre 2, seulement si un essai le justifie. L'agent du moteur travaille d'après les articles et n'écrit ni les références ni les seuils |
| Entrée | D0 close ; corpus et seuils figés en R0, avant tout résultat du moteur |
| Passage | Tous les cas non négociables passent, rejoués depuis un clone propre. Les cas pré-enregistrés ont été exécutés et leur résultat est conservé, réussi ou non, avec l'explication dans les limites. Les références de non-régression sont créées selon la procédure écrite en R0. Fiche de modèle, limites, protocole et matrice de validation livrés |
| Ouvert | Schéma 2D (O1) et code tiers servant d'oracle (O7) : porte R0. Ordre 2 (O8) : pendant D1, sur essai. Charge des lots : porte R0 (O10) |

### D2. Studio et première étude ([plan](d2.md))

| | |
|---|---|
| But | Un ingénieur ouvre un exemple, lance un calcul, lit une courbe et compare deux variantes. C'est le démonstrateur 1 |
| Contenu | Import du terrain avec provenance et contrôles de qualité. Studio conforme aux maquettes : carte, curseur temporel, courbes synchronisées, coupe, comparaison de deux variantes, export. Deux exemples prêts à calculer |
| Entrée | D1 close ; maquettes et missions d'usage passées en revue en R0 |
| Passage | Un projet synthétique et un projet sur données publiques sont rejouables par la CLI, avec les mêmes empreintes de champs. Chaque écran correspond à une ligne de `docs/PRODUCT.md`. Le profil `logiciel` passe. Le profil `usage` atteint ses seuils : des agents sans contexte, de deux fournisseurs, déroulent le parcours de dix minutes à partir du seul `README.md`, puis les missions d'ingénieur. Les résultats partiels ou non convergés sont marqués comme tels. Prise en main et exemple guidé livrés |
| Ouvert | Site (O2), moteur de rendu (O3), cadre d'interface (O4), lecture des rasters et format d'export (O5), bibliothèque de courbes (essai E6) : porte R0. Orientation : valeur par défaut V8, confirmée à la porte R0. Charge des lots : porte R0 (O10) |

### C1. Campagnes ([plan](c1.md))

| | |
|---|---|
| But | Lancer N calculs indépendants, en local puis sur un ordonnanceur de cluster |
| Contenu | Campagne locale. Lot produit par la CLI, soumis par une commande explicite à un Slurm local en conteneur, puis collecte et vérification |
| Entrée | D1 close. C1 avance en parallèle de D2 |
| Passage | Soumission, suivi, annulation, collecte et rejeu démontrés sur le Slurm local. L'essai sur un cluster réel est noté « non fait » tant qu'aucun accès n'existe (V16, X8) |
| Ouvert | Tout le détail des lots : fixé à l'entrée de la phase |

### D5. Passage à l'échelle ([plan](d5.md))

| | |
|---|---|
| But | Tenir dans le temps visé un calcul que la machine de référence ne tient plus, sans perdre la preuve |
| Contenu | Carte graphique d'abord. Calcul distribué seulement si un cas réel dépasse un nœud. Le moteur CPU prouvé reste l'oracle |
| Entrée | D2 close. C'est la première phase après le démonstrateur 1 : elle porte l'objectif de vitesse du cap (CAP-1 de `docs/PRODUCT.md`). Si le moteur sur processeur atteint déjà cette cible, D5 se réduit à son lot de mesures |
| Passage | Comparaison au moteur CPU, à une tolérance par norme et par cas, fixée avant l'essai. Jamais l'identité |
| Ouvert | Existence même du besoin : mesurée à l'entrée. Bibliothèque et simple précision (O9) : essai borné à l'entrée. Détail des lots : entrée de la phase |

### D3. Modèle 1D et emboîtement ([plan](d3.md))

| | |
|---|---|
| But | Un bief 1D de la même famille que le 2D, relié au 2D dans un seul sens, avec un bénéfice mesuré |
| Contenu | Solveur 1D d'un bief. Emboîtement à sens unique, avec sa condition de validité. Mesure du bénéfice : coût du 1D plus 2D contre coût du tout 2D, à précision égale |
| Entrée | D5 close ; cas du 1D et du couplage figés avant le code |
| Passage | Le 2D prouvé sert d'oracle ; les solutions analytiques 1D passent. Le critère de bénéfice est mesuré : s'il échoue, l'échec est conservé, le 1D reste `à l'étude`, et la suite continue |
| Ouvert | Cas, seuils et critère de bénéfice : figés à l'entrée de la phase, avant le code. Détail des lots : entrée de la phase |

### D6. Alpha intégrée ([plan](d6.md))

| | |
|---|---|
| But | Livrer une alpha de ce qui est prouvé, avant d'ouvrir une nouvelle classe numérique |
| Contenu | Bureau, web local, CLI et MCP sur le même contrat. Installateurs Linux et Windows, non signés (V17). Version reproductible, avec son rapport de validation et ses limites |
| Entrée | D3 et D5 closes |
| Passage | Profils `logiciel` et `usage` ; installation sur systèmes vierges. La fluidité sous Windows reste déclarée non mesurée. Remettre l'alpha à un utilisateur réel est une décision du porteur (X6) |
| Ouvert | Systèmes pris en charge (question Q10 de `docs/PRODUCT.md`) et détail des lots : entrée de la phase |

### D4a. Modèle local non hydrostatique ([plan](d4a.md))

| | |
|---|---|
| But | Étudier un écoulement local où la pression n'est plus hydrostatique, avec un modèle en couches qui prolonge le 2D |
| Contenu | Déversoirs à crête large, ressauts ondulés, courbure modérée. Un système linéaire à chaque pas de temps : c'est une autre classe numérique que le 2D explicite |
| Entrée | D6 close ; corpus et seuils figés avant le premier code |
| Passage | Mesures de laboratoire publiées et code tiers exécuté. Risque modéré à élevé |
| Ouvert | Famille de modèle, bibliothèque d'algèbre, corpus et seuils, détail des lots : entrée de la phase, par essais bornés |

### D4b. CFD 3D, essai de recherche borné ([plan](d4b.md))

| | |
|---|---|
| But | Répondre à une question de recherche, pas développer un produit |
| Contenu | Une question, un cas de laboratoire publié, des critères pré-enregistrés, une boîte de temps. Jets, nappes décollées, écoulements sous vanne |
| Entrée | D4a close |
| Passage | Confrontation aux mesures publiées, verdict selon les critères pré-enregistrés. L'échec se conserve ; la réussite ouvre seulement des lignes `à l'étude`. Risque très élevé, jamais sur le chemin critique |
| Ouvert | La question, le cas et les critères : pré-enregistrés à l'entrée de la phase. D4b ne dépasse pas son essai sans demande du porteur |

Aucune phase après D2 ne démarre avant que D1 ait passé ses preuves.

## 3. Les portes, sans attente

Aucune porte n'attend une personne. Une porte passe quand quatre conditions sont réunies :

1. Les preuves de passage existent, et ce sont des artefacts produits par des programmes (rapport de validation, journal de CI, rapport d'usage).
2. Les profils exigés ont été rejoués depuis un clone propre, sur la machine de référence (V5).
3. Le contradicteur, un autre modèle que l'auteur et d'un autre fournisseur quand c'est possible, a relu les preuves et n'a plus d'objection bloquante écrite.
4. Le nettoyage de fin de phase est fait, et son compte rendu est joint.

| Si la porte ne passe pas | Suite |
|---|---|
| Une preuve manque à l'échéance, hors cas non négociable | Clôture dégradée : la capacité reste `à l'étude` ou sort du lot, et l'écart est écrit dans la clôture |
| Le contradicteur maintient une objection bloquante | Deux tours de correction au plus, puis clôture dégradée sur le point contesté |
| Un cas non négociable échoue (invariant exact, ordre de convergence ; dans les tests d'usage, parcours de référence ou lecture d'un résultat) | La phase ne passe pas. Une boîte de correction, renouvelée une fois. Ensuite, tout ce qui en dépend s'arrête et le pilote le signale au porteur. Aucun seuil n'est déplacé pour repartir |

C'est le seul arrêt prévu : la chaîne s'arrête d'elle-même plutôt que d'avancer sur une physique fausse. À partir de la porte R0, chaque porte comprend aussi la lecture du `README.md` de la racine par trois lecteurs sans contexte, de même que chaque PR qui le modifie.

## 4. Ce qui est ouvert, et où cela se ferme

| Sujet | Fixé quand, par qui | Écrit où |
|---|---|---|
| Schéma 2D (O1) | Porte R0, fil science et contradicteur | Décision d'architecture ; [d1.md](d1.md) |
| Code tiers servant d'oracle (O7) | Vague 2 de R0, fil validation | Décision d'architecture ; [d1.md](d1.md) |
| Site et orientation du démonstrateur (O2, V8) | Porte R0, agent de synthèse | `docs/data/sites.md` ; [d2.md](d2.md) |
| Moteur de rendu (O3), cadre d'interface (O4), bibliothèque de courbes | Porte R0, agent d'architecture, sur essais | Décisions d'architecture ; [d0.md](d0.md), [d2.md](d2.md) |
| Format des champs, contrats, lecture des rasters (O5) ; budgets de CI (O6) | Vague 1 de R0, agent d'architecture, sur essais | Décisions d'architecture ; [d0.md](d0.md), `docs/testing.md` |
| Valeurs des paramètres de D0 à D2, reprise des lots qu'elles changent, charge et plafond (O10) | Porte R0, agent de synthèse | Les trois plans, qui passent à l'état `prêt` |
| Ordre 2 du solveur (O8) | Pendant D1, pilote, sur essai | Décision d'architecture |
| Stratégie GPU (O9) | Entrée de D5, agent d'architecture, sur essai | Décision d'architecture |
| Tout le détail des phases C1, D3, D5, D6, D4a, D4b | Entrée de chaque phase, pilote, relu par le contradicteur | Le plan de la phase, qui passe à l'état `prêt` |
| Licence, visibilité du dépôt, nom public, contact extérieur, publication, dépense | Le porteur, quand il le souhaite. Rien n'en dépend | [decisions.md](decisions.md), liste X |

## 5. Règles communes

### 5.1. Structure d'un plan

Un plan contient : un en-tête, le but, le périmètre, les conditions d'entrée, les paramètres ouverts, les lots, les vérifications et les preuves de passage, la documentation livrée, les valeurs par défaut utilisées, les risques, le nettoyage de fin de phase, et une section « Clôture » vide. Il ne recopie ni `docs/PRODUCT.md` ni une fiche de modèle : il y renvoie. Les seuls fichiers du dépôt nommés d'après une phase sont les plans.

### 5.2. Structure d'un lot

Un lot est la plus petite unité de travail confiée à un agent. Un plan `prêt` le décrit ainsi : objectif ; agent proposé (rôle et modèle par défaut, puis qui vérifie) ; lots dont il dépend ; fichiers créés ou modifiés ; identifiants de `docs/PRODUCT.md` servis, ou le mot « technique » ; preuve, c'est-à-dire un artefact produit par un programme, avec la commande qui le produit ; nettoyage ; étapes numérotées. Une esquisse reçoit ce détail quand elle est affermie.

1. Un lot, une branche, un espace de travail git, une PR, ouverte en brouillon dès la première étape : elle réserve le lot et son état s'y lit. Un commit poussé par étape. `scripts/ci.sh` passe en local avant le push.
2. La PR déclare l'identifiant servi ou « technique », les valeurs par défaut appliquées, la preuve et le compte rendu de nettoyage.
3. La fusion est automatique quand la CI passe : personne ne l'approuve, et aucune protection de branche n'est requise. Sur le moteur et sur `validation/` (cas, références, missions, seuils), il faut en plus l'accord écrit du contradicteur : une ligne de la PR (rôle, modèle, commit relu). Avec une seule identité GitHub, c'est une discipline tracée, pas un verrou (V6).
4. Le statut d'une ligne de `docs/PRODUCT.md` change dans la PR qui livre, avec sa preuve.
5. Un lot se termine par son nettoyage. Chaque contrôle nouveau est d'abord essayé sur une entrée volontairement fausse, et doit échouer (témoin négatif).
6. Aucun document ni script nommé d'après un lot ou une date.

### 5.3. Vérifications, preuves et tests d'usage

La CI GitHub vérifie que le dépôt est sain, en 5 minutes au plus. Elle ne qualifie pas la physique : les validations scientifiques tournent en local, aussi longtemps qu'il faut, par un script unique, `scripts/validate.sh <profil>`. Le détail est dans `docs/testing.md`, écrit en S0.

| Profil | Durée cible | Quand |
|---|---|---|
| `smoke` | 30 s | Dans la CI, à chaque PR |
| `rapide` | 5 min | Avant de pousser un changement de physique |
| `standard` | 45 min | Une fois par jour quand le moteur a changé, sur la machine de référence |
| `logiciel` | 15 min | Avant de fusionner une PR d'interface ou d'API |
| `usage` | 30 à 90 min | Avant chaque porte d'une phase qui livre un écran |
| `etendu` | Plusieurs heures | Avant une porte de phase ou un chiffre publié |
| `campagne` | Plusieurs jours | Sur décision du pilote, inscrite au plan de la phase |

Une preuve est un artefact rejouable, jamais la déclaration d'un agent. Un cas de validation est une donnée, pas un script, et ses seuils sont figés avant l'exécution. Un échec significatif se conserve ; un seuil ne se déplace pas pour faire passer un cas. Sans relecteur humain, quatre moyens indépendants du modèle qui écrit tiennent lieu de relecture : le calcul du résidu des formules par un programme, un code tiers reconnu exécuté en local, un second fournisseur de modèles, des mesures publiées en fichiers ([r0.md](r0.md), section 5). Les preuves d'une porte sont conservées sous `validation/reports/gates/<phase>/`.

Tests d'usage : aucune personne n'essaie l'application. Des agents sans contexte le font, selon un protocole écrit avant l'interface : trois personas, des missions dites avec les mots du métier, une réussite vérifiée par programme et jamais déclarée par le testeur, des testeurs de deux fournisseurs et d'un petit modèle, des traces conservées. Un tiers des missions reste en réserve hors du dépôt jusqu'à la porte, pour que l'interface ne leur soit pas ajustée. Les maquettes sont revues de la même façon. C'est un plancher, pas une preuve d'utilisabilité, et tout document le dit.

### 5.4. Rôles et modèles : une répartition proposée

Ce tableau, et le champ « Agent proposé » de chaque lot, donnent une répartition par défaut. Le porteur décide des agents qu'il lance : leur nombre, le modèle de chaque rôle, une session par phase ou par lot, le parallélisme, l'outil d'orchestration, l'enchaînement des phases.

| Rôle | Mission | Modèle proposé par défaut |
|---|---|---|
| Pilote | Tient les plans, applique les valeurs par défaut, tient les portes, écrit les clôtures | Fable |
| Science | Fiches de modèle, schémas, dérivations | Fable |
| Vérification | Références, seuils, cas, écrits avant et sans le moteur | Fable pour la conception, Opus pour la rédaction |
| Contradicteur | Cherche les contre-exemples avant chaque porte ; écrit l'oracle et le programme de résidu ; donne son accord sur les fusions du moteur et de `validation/` | Effort élevé ; un autre modèle que l'auteur, d'un autre fournisseur quand c'est possible (V4) |
| Architecture | Contrats, frontières, décisions, essais techniques | Fable pour les choix, Opus pour la réalisation |
| Développement | Implémente les lots, remanie le code | Opus |
| Exécution | Lance les tests et les validations, rejoue les portes, trie les échecs, fait le nettoyage | Sonnet |
| Produit et interface | `docs/PRODUCT.md`, parcours, missions d'usage, maquettes | Opus |
| Testeurs d'usage et lecteurs naïfs | Pilotent l'application ou lisent le `README.md` sans rien connaître du projet | Sonnet, un modèle d'un autre fournisseur et un petit modèle ; session neuve à chaque passe |

Quatre exigences ne se relâchent pas, parce que la preuve en dépend. Celui qui implémente ne fixe ni les références, ni les seuils, ni les missions d'usage. L'agent du moteur travaille d'après les articles : les codes tiers sont exécutés, jamais lus par lui. La relecture contradictoire vient d'un autre modèle que l'auteur, d'un autre fournisseur quand c'est possible ; le programme de résidu et l'oracle sont écrits ainsi. Une preuve est un artefact produit par un programme, et un testeur d'usage ne lit ni le code, ni les maquettes. Si aucun second fournisseur n'est utilisable, un autre modèle que celui de l'auteur relit, la mention « second fournisseur : non disponible » est portée, le pilote le signale, et le travail continue.

### 5.5. Valeurs par défaut

Dans le doute, un agent applique la valeur par défaut écrite dans [decisions.md](decisions.md) et note son choix dans la PR. Un point ouvert (O) est tranché par un agent, sur essai ou sur mesure, par une décision d'architecture de 30 lignes au plus, que relit le contradicteur. Une décision réservée au porteur (X) n'est jamais prise par un agent, et ne bloque rien. Un agent ne crée aucun compte, n'engage aucune dépense et ne publie rien hors du dépôt.

### 5.6. Clôture et archivage

Quand la porte passe, le pilote :

1. Remplit la section « Clôture » du plan : preuves, échecs conservés, changements de seuils, fusions protégées, exceptions, valeurs par défaut utilisées, idées laissées `à l'étude`, compte rendu du nettoyage, questions pour le porteur.
2. Met à jour `docs/PRODUCT.md` : statuts livrés, et passage à `prévu` des seules capacités inscrites au périmètre de la phase suivante (V11).
3. Déplace le plan dans `archive/` et corrige dans la même PR les renvois vers ce plan.
4. Met à jour le tableau de la section 1, celui de la section 4 des conventions et [etat.md](etat.md), affermit le plan suivant si c'est une esquisse, le passe à `actif` avec sa date de début, et réexamine la section 8.
5. Signale la clôture au porteur, dans la session qui a lancé l'exécution. La section « Clôture » tient lieu de compte rendu de phase. Aucune réponse n'est attendue.

## 6. Nettoyage régulier

Un seul point d'entrée, `scripts/clean.sh <portée>`, livré en S0. Sans option il liste ce qu'il supprimerait ; avec `--apply` il le supprime, puis affiche son compte rendu.

| Quand | Ce qui est traité |
|---|---|
| À la fin de chaque lot (portée `lot`) | L'espace de travail git et la branche du lot, ses conteneurs, ses processus, ses fichiers temporaires |
| À la fin de chaque phase, avant la porte (portée `phase`) | En plus : images, volumes, réseaux et cache de construction Docker du projet ; prototypes jetables de la phase ; caches de compilation ; traces et rapports non conservés ; caches et artefacts GitHub ; branches distantes fusionnées |
| Chaque semaine d'activité | Un listage complet par l'agent d'exécution, pour attraper ce qu'un lot interrompu a laissé |

Tout ce qu'un agent crée hors de git porte l'étiquette du projet. Le script ne touche qu'à ce qui la porte, n'emploie aucune commande de purge globale, ne supprime jamais un travail non enregistré ni une preuve, et ne touche à rien qui appartienne à un autre projet de la machine. La preuve du nettoyage est son compte rendu, collé dans la PR du lot ou dans la clôture du plan. Une porte exige un listage vide, ou des restes justifiés un par un.

## 7. La place du porteur du projet

- Il lance l'exécution des plans : les agents ne se lancent pas seuls. Ensuite, rien ne l'attend. Il décide des agents qu'il lance et de la façon de les lancer ; [lancement.md](lancement.md) en propose une, et dit comment reprendre.
- Avant de lancer, il règle les autorisations des sessions : c'est le seul réglage qui lui revient, et aucun agent ne le modifie.
- Il est informé : une clôture à chaque fin de phase, un signalement en cas d'arrêt.
- Il peut intervenir à tout moment : changer une valeur par défaut, l'ordre des phases, une ligne de `docs/PRODUCT.md`, une maquette. Son avis prend effet au lot suivant. Ce qui est déjà fusionné est repris par un nouveau lot, pas défait.
- Lui seul prend les décisions qui engagent la société vers l'extérieur (liste X). Aucune ne bloque une phase.

## 8. Ce qui ferait changer l'ordre après le démonstrateur 1

| Événement | Effet |
|---|---|
| Un avis du porteur, ou le retour d'un utilisateur réel s'il en sollicite un | L'ordre change à la phase suivante. Par exemple, D4a passe avant D3 si le besoin « ouvrages » se confirme |
| Le moteur sur processeur atteint déjà la cible de vitesse du cap | D5 réduite à son lot de mesures, D3 avancée |
| D2 montre que la grille uniforme rend le démonstrateur infaisable | Un essai « maillage » passe avant D3 |
| Le critère de bénéfice de D3 échoue | Échec conservé ; le 1D reste `à l'étude`, la suite continue |
| La carte graphique de la machine de référence n'est pas utilisable par les agents | D5 passe après D3 et D4a ; ce report écrit tient lieu de condition sur D5 pour l'entrée de D6 |

## 9. Ce qui reste hors du dépôt

Le dossier de conception contient de la prospection : il reste sur la machine de référence (V7). Trois moments en dépendent, et s'exécutent donc sur cette machine : S0, qui copie la référence du produit et transcrit les règles dans le dépôt ; R0, dont les prototypes jetables sont rangés hors du dépôt puis détruits ; les portes des phases qui livrent un écran, où se jouent les missions d'usage de réserve. Tout le reste s'exécute à partir d'un clone. Aucun nom de personne, de client ni de prospect n'entre dans le dépôt, et seules des données publiques sous licence ouverte y entrent (X12). Les secrets de développement, dont le jeton d'accès à l'API de GitHub, vivent dans un fichier `.env` du dossier parent du clone, hors de tout dépôt : un agent le charge au moment de s'en servir, ne l'affiche ni ne le recopie jamais, et ne s'en sert que pour ce dépôt.

Performance : on mesure tôt (débit du noyau dès le fil vertical, accélération par fils, mémoire, fluidité, durée de la CI), sans seuil bloquant, et on ne ferme rien par l'architecture. Un seul critère est bloquant dès D1 : la durée des contrôles physiques de la CI.
