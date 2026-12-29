# Lancer et reprendre l'exécution

> État au 29 décembre 2026. Ce fichier est une aide, pas une règle. Les plans disent quoi faire, dans quel ordre et quoi prouver. Ils ne disent pas qui le fait : **le porteur du projet choisit les agents qu'il lance**, leur nombre, leur modèle et la façon de les enchaîner. Le déroulé des phases est dans le [guide](README.md), les règles dans [conventions.md](conventions.md), l'avancement dans [etat.md](etat.md).

## 1. Ce qui est libre, ce qui ne l'est pas

| Libre, au choix du porteur à chaque lancement | Exigé, parce que la preuve en dépend |
|---|---|
| Le nombre d'agents, et le modèle de chacun | Celui qui implémente ne fixe ni les références, ni les seuils, ni les missions d'usage |
| Un agent pour toute une phase, pour un fil, ou pour un seul lot | La relecture contradictoire vient d'un autre modèle que l'auteur, d'un autre fournisseur quand c'est possible |
| Ce qui tourne en même temps | L'agent qui écrit le moteur ne lit aucun code tiers |
| L'outil qui lance et enchaîne les agents | Une preuve est un artefact produit par un programme, rejouable, jamais une déclaration |
| L'enchaînement d'une phase à la suivante, ou l'arrêt après chaque phase | Un lot se termine par son nettoyage et par la mise à jour de [etat.md](etat.md) |

Les rôles et les modèles écrits dans les plans et dans [conventions.md](conventions.md) sont une répartition proposée par défaut. Elle se remplace sans toucher aux plans.

## 2. Avant le premier lancement

Cinq conditions pratiques, quelle que soit la façon de lancer. Le lot S0-5 les relève et écrit le résultat dans le dépôt.

| Condition | Pourquoi | Si elle manque |
|---|---|---|
| Un accès à l'API de GitHub pour les agents (ouvrir une PR, lire le résultat de la CI, fusionner) | La pratique « un lot, une PR, fusion quand la CI passe » en dépend. Il est fourni par la variable `GH_TOKEN` du fichier `.env` placé dans le dossier parent du clone, hors de tout dépôt git | Les agents poussent leurs branches mais ne peuvent ni ouvrir de PR ni lire la CI. Ils le signalent |
| Un second fournisseur de modèles appelable par un agent | Sans lui, aucune relecture n'est indépendante du modèle qui écrit | Chaque point concerné porte la mention « second fournisseur : non disponible », et le travail continue |
| Docker utilisable sans confirmation | Code tiers servant d'oracle, outils d'analyse absents de la machine, ordonnanceur local | Les lots concernés sont reportés, et l'écart est écrit dans la clôture |
| Des sessions qui n'attendent pas de confirmation dans le dossier du projet | Sinon chaque commande attend une personne | Les agents ne peuvent pas avancer seuls |
| La machine de référence allumée pendant les validations longues | Les profils longs y tournent | La validation reprend au prochain démarrage ; une seule à la fois |

Les secrets de développement vivent dans ce fichier `.env`, et nulle part ailleurs. Un agent le charge au moment de s'en servir, ne l'affiche jamais, ne le recopie ni dans le dépôt, ni dans une PR, ni dans un journal, et ne s'en sert que pour ce dépôt : le jeton est personnel et ouvre d'autres dépôts.

## 3. Plusieurs façons de lancer

Aucune n'est imposée. Elles se combinent, et le porteur peut en changer d'une phase à l'autre.

| Façon | Ce que le porteur lance | Quand elle convient |
|---|---|---|
| Un pilote par phase | Un agent qui lit le plan de la phase, répartit les lots à des sous-agents, tient la porte et écrit la clôture | Pour laisser tourner une phase entière sans y revenir |
| Un agent par fil | Un agent pour la science, un pour les données, un pour les essais, un pour le produit | Pour R0, dont les fils avancent côte à côte, ou pour suivre un sujet de près |
| Un agent par lot | Un agent sur un lot choisi dans [etat.md](etat.md) | Pour un lot délicat, pour essayer un modèle, ou pour garder la main sur l'ordre |
| Une orchestration | Un outil qui lance plusieurs agents selon un scénario écrit | Pour un travail répétitif et bien cadré, par exemple une série d'essais |

Dans tous les cas, l'agent trouve dans le dépôt ce qu'il lui faut : le guide, le plan de la phase, [etat.md](etat.md), les PR. Aucune façon de lancer ne demande de modifier un plan.

## 4. Une consigne type, à adapter

Pour une phase entière :

```text
Tu conduis la phase <PHASE>. Travaille dans ce dépôt, sans attendre personne.
1. Lis docs/plans/README.md, conventions.md, decisions.md, lancement.md, puis le plan de
   la phase. Lis docs/plans/etat.md, regarde les PR ouvertes et les espaces de travail git.
2. Vérifie les conditions d'entrée. Si l'une manque, dis laquelle.
3. Exécute les lots dans l'ordre du plan, avec les agents que je t'indique ou, à défaut,
   avec la répartition proposée. Lance en même temps les lots que le plan dit indépendants.
4. Dans le doute, applique la valeur par défaut de decisions.md et note-la. Ne prends
   aucune décision réservée au porteur.
5. Pour chaque lot : preuve produite par un programme, PR, nettoyage, mise à jour de etat.md.
6. À la fin : porte, clôture, nettoyage de phase. Termine par un compte rendu de dix lignes.
```

Pour un seul lot : « Fais le lot `<LOT>` du plan `docs/plans/<phase>.md`. Lis d'abord le guide, les conventions et [etat.md](etat.md). Rends la preuve du lot, sa PR, son nettoyage, et mets [etat.md](etat.md) à jour. »

Pour enchaîner : ajouter « quand la porte passe, enchaîne sur la phase suivante du guide, jusqu'à `<PHASE>` incluse ». Sans cette phrase, l'agent s'arrête après la clôture.

## 5. Ce qui peut tourner en même temps

C'est une information tirée des dépendances entre lots, pas une obligation.

| Phase | Peut avancer côte à côte | Doit se suivre |
|---|---|---|
| S0 | Les fichiers de tête et le script de nettoyage | Le relevé de la machine et des accès, puis l'amorce, puis les contrôles, puis le reste |
| R0, vague 1 | Le fil vertical, la science, les accès aux données, les essais d'outillage, les premières maquettes | Les lots d'un même fil |
| R0, vague 2 | Le corpus et ses seuils, l'essai de rendu, les sites, les maquettes détaillées | La synthèse, puis la porte |
| D0 à D2 | Les lots que le plan dit indépendants | D0, puis D1, puis D2 |
| C1 | Toute la phase, à côté de D2 | Après la clôture de D1 |

Deux limites viennent de la machine de référence : une seule validation longue à la fois, et pas plus d'agents simultanés qu'elle n'en supporte. Chaque agent travaille dans son propre espace de travail git.

## 6. Quand un agent s'arrête

| Cas | Ce qu'il fait |
|---|---|
| Ce qu'on lui a demandé est fini | Il rend son compte rendu. Pour une phase : la section « Clôture » du plan |
| Un cas non négociable échoue encore après deux boîtes de correction | Il arrête ce qui en dépend, laisse avancer le reste, et le signale. Aucun seuil n'est déplacé |
| Une condition de la section 2 manque | Il continue ce qui n'en dépend pas, écrit l'écart, et le signale |
| Une décision réservée au porteur serait nécessaire | Il avance avec ce que [decisions.md](decisions.md) prévoit « en attendant » |
| La session est interrompue | Rien n'est perdu : voir la section 8 |

Un doute n'est pas un cas d'arrêt : l'agent applique la valeur par défaut et le note.

## 7. Ce qui remonte au porteur

- À chaque fin de phase : la section « Clôture » du plan (preuves, échecs conservés, changements de seuils, valeurs par défaut utilisées, idées laissées `à l'étude`, questions).
- En cas d'arrêt : quelques lignes, avec ce qui est bloqué et ce qui continue.
- L'avancement lot par lot se lit dans [etat.md](etat.md) et dans les PR, sans que personne ait à le demander.

Le porteur peut intervenir à tout moment : changer une valeur par défaut, l'ordre des phases, une ligne de `docs/PRODUCT.md`, une maquette, ou les agents eux-mêmes. L'effet est pris au lot suivant. Ce qui est déjà fusionné est repris par un nouveau lot, pas défait.

## 8. Reprendre après une interruption

1. Lancer un agent neuf, avec la même consigne.
2. Il lit [etat.md](etat.md), les PR ouvertes et la liste des espaces de travail git.
3. Un lot `fait` n'est jamais refait. Un lot `en cours` est repris depuis sa branche si elle existe et que sa PR est saine ; sinon il est refait, après nettoyage de ses restes.
4. Il note la reprise dans [etat.md](etat.md) et continue.

## 9. Tenir l'avancement

[etat.md](etat.md) porte une ligne par lot des phases ouvertes : son état (`à faire`, `en cours`, `fait`, `reporté`), sa PR, sa preuve. Il est mis à jour dans la PR du lot. À la clôture d'une phase, ses lignes partent dans la section « Clôture » du plan archivé, et les lots de la phase suivante sont ajoutés.
