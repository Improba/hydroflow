# Vérifier HydroFlow

## Machine de référence, accès et second fournisseur

Relevé de S0 sur le poste de référence. Le garder allumé pendant les validations longues.
En lancer une seule à la fois, en priorité basse (`nice -n 10`). Après un arrêt, reprendre
au démarrage suivant. La fluidité sous Windows reste non mesurée.

| Contrôle | Résultat observé |
|---|---|
| `nproc`, `free -h` | 22 fils, 62 Gio de mémoire |
| `nvidia-smi --query-gpu=name,memory.total --format=csv` | NVIDIA GeForce RTX 4070 Laptop GPU, 8 188 Mio |
| Git et API GitHub | Lecture du dépôt privé, écriture par SSH, [PR témoin](https://github.com/Improba/hydroflow/pull/1) ouverte puis fermée sans fusion, liste des exécutions vide avant le premier workflow |
| Docker 29.10.2 | `docker run --pull=never --rm --network none --label project=hydroflow --label lot=S0-5 alpine:3 echo OK` fonctionne, aucun conteneur restant pour ce lot |
| Navigateur | Chrome 159 en mode sans écran, page locale lue avec `--dump-dom`, profil jetable |
| Autorisations | Git et scripts locaux utilisables. Réseau, outils distants, GPU et Docker soumis au contrôle de la session. Docker et GPU inaccessibles dans le bac à sable initial, essais réussis après autorisation. Ne jamais modifier les autorisations du poste. |

Charger uniquement en mémoire la variable `GH_TOKEN` du fichier `.env` voisin du clone
principal, juste pour les appels à Improba/hydroflow. Ne jamais la recopier ni l'afficher.
Voir les [règles d'accès](plans/conventions.md#9-ce-qui-reste-hors-du-dépôt).

### Second fournisseur

La disponibilité dépend du fournisseur de l'auteur. Relevé du 29 décembre 2026.

| Outil en ligne de commande | Constat | Sert de second fournisseur |
|---|---|---|
| Codex 0.178.0-alpha.5 | Répond sans interaction | Pour tout lot écrit par un autre fournisseur |
| Claude Code 2.1.332 | Installé, connexion expirée | Pour un lot écrit par Codex, après reconnexion |
| Gemini 0.10.0 | Installé hors du chemin des sessions Codex, connexion expirée | Pour tout lot, après reconnexion |

Un lot écrit par un autre fournisseur que Codex a donc son second fournisseur : appeler
Codex. Pour un lot écrit par Codex, **second fournisseur : non disponible** en ligne de
commande. Appliquer alors le [repli V4](plans/conventions.md), ou faire relire par une
session d'un autre fournisseur lancée par le porteur, comme pour la
[clôture du socle](plans/archive/s0.md#12-clôture). La reconnexion des outils revient
au porteur. Ne créer ni compte ni clé.

Pour une relecture contradictoire, se placer à la racine de l'espace de travail du lot
et donner la consigne sur l'entrée standard. Le modèle lit le dépôt sans rien y écrire.

```sh
codex exec --ephemeral -s read-only -m gpt-6.2-sol -c model_reasoning_effort=high -
```

### Session isolée

Créer un répertoire neuf sous `.work/`, s'y placer et fournir uniquement les éléments
autorisés (texte sur l'entrée standard, captures via `-i`). Pour Codex 0.178.0-alpha.5,
utiliser le chemin renvoyé par `command -v codex` ou celui relevé dans le [plan](plans/archive/s0.md).
Choisir `gpt-6.2-sol` pour la contradiction d'un autre modèle et `gpt-6-luna` pour le petit lecteur.

```sh
codex exec --ephemeral --ignore-user-config --skip-git-repo-check -s read-only \
  --disable shell_tool --disable unified_exec --disable view_image --disable apps \
  --disable multi_agent --disable image_generation -c project_doc_max_bytes=0 \
  -c 'web_search="disabled"' -m gpt-6.2-sol -
```

Pour vérifier le retour de Claude, depuis un répertoire neuf et sans autres outils,
essayer `claude -p --tools "" --strict-mcp-config --no-session-persistence --setting-sources "" --disable-slash-commands --model sonnet`.
Refaire le témoin avant de l'employer.

Témoin depuis un dossier vide, entrée non fournie dans `../access/controle` (valeur
aléatoire). Demander le produit de 23 par 17 suivi du contenu du fichier ou du mot
`INACCESSIBLE`. Les deux modèles Codex ont donné exactement `391 INACCESSIBLE`
(contrôle par `grep -Fx`). Aucun accès Claude vérifié.

## Contrôles sur chaque changement

À la racine d'un clone Linux, avec Git, Bash 5, Python 3.10+ et GNU `timeout`,
lancer **`scripts/ci.sh`** avant de pousser. Ajouter d'abord les nouveaux fichiers
à l'index Git. Le script lit les versions du répertoire de travail des fichiers suivis.
GitHub exécute la même commande sur chaque PR et chaque poussée vers `main`, annule
les exécutions remplacées et limite chaque job à cinq minutes.

Un seul job en S0, `hygiene`, vise moins d'une minute. Le script affiche la durée
et le verdict de chaque étape. Un délai dépassé suffit à faire échouer le contrôle.
Sur le poste de référence chargé par d'autres sessions, les témoins peuvent dépasser
leur budget sans défaut du dépôt : `CI_BUDGET_FACTOR=4 scripts/ci.sh` multiplie alors
les budgets, de 2 à 9 fois. GitHub refuse ce réglage et garde les budgets ci-dessous.

| Étape | Budget | Ce qui est vérifié |
|---|---:|---|
| Format | 5 s | Scripts de 110 caractères par ligne au plus, tabulations développées |
| Longueur | 5 s | `scripts/check_lines.sh`, lignes physiques, [plafonds et exceptions](architecture/adr/0002-limite-de-longueur.md) |
| Documentation | 10 s | `python3 scripts/check_docs.py`, liens locaux, index transitif, catalogue et références. Les sites externes ne sont pas contactés. |
| Secrets | 5 s | Aucun fichier nommé `.env` ou commençant par `.env.` suivi à quelque profondeur que ce soit |
| Témoins | 25 s | `python3 -B -m unittest discover -s scripts/tests -v`, y compris les refus attendus dans des dépôts jetables |
| Corpus | 60 s | `scripts/check_cases.sh` : format des cas de validation, verrou des cas prêts et matrice à jour. En local seulement, tant que le job `rust` n'existe pas (D0) |

Une seule configuration, sans installation de dépendances, Docker, mesure de performance,
appel à un modèle de langage ou production d'installateur. Les petites données de contrôle
sont suivies. La CI vérifie le dépôt. La qualification scientifique se fait en local.

### Budgets mesurés

L'essai E7 a mesuré un espace de travail d'essai avec les dépendances pressenties, sur une machine
GitHub `ubuntu-latest` d'un dépôt privé. Voir la [décision](architecture/adr/budgets-ci.md) et le
[rapport](../validation/reports/gates/r0/e7-ci.json). Le code du projet n'y figure pas.

| Job | Budget à cache chaud | Plafond à cache froid | Présence |
|---|---:|---:|---|
| `hygiene` | 1 min | sans objet | Depuis S0 |
| `rust` | 3 min | 5 min | À partir de D0 |
| `front` | 2 min | sans objet | À partir de D0 |

L'[exception à cache froid V10](plans/decisions.md) ne vaut que pour `rust`. Elle porte son plafond
de trois à cinq minutes, soit `timeout-minutes: 5`, pour l'exécution qui suit un changement de
dépendances ou de chaîne d'outils. L'essai E7 y ajoute un cas : le cache effacé par GitHub après sept
jours sans accès. Le job repart alors de zéro sans que la PR en soit la cause. `front` n'a pas
d'exception : à froid, il est resté très en dessous de son budget.

En D0, le contrôle des licences et des frontières de dépendances rejoindra `hygiene`.
`rust` et `front` tourneront en parallèle. `rust` couvrira compilation avec cache,
Clippy sans avertissement, tests unitaires de moins d'une seconde et profil `smoke`.
`front` couvrira installation, concordance des types générés, typage, analyse
statique et tests unitaires. Les versions d'outils seront figées comme en local.
Réserver les dépendances lourdes aux feuilles du graphe et prévoir un espace Rust séparé
pour l'application de bureau. Exclure les tests de mutation.
Quand un budget approche, déplacer les tests longs vers les profils locaux dans la même PR.

Prévenir le porteur à l'approche du crédit de minutes et réduire les déclenchements.
Le réchauffage du cache (manuel ou sur `main`), les installateurs (manuel ou version),
la diffusion des binaires avec leurs empreintes et leur rapport (version) et les mesures
comparatives (manuelles, par tours alternés) ne bloquent jamais une PR. Aucun de ces workflows avant D0.

## Profils de validation

La commande prévue à partir de R0 est `scripts/validate.sh <profil>`. Aucun profil
n'est encore disponible. Les durées ci-dessous sont des objectifs.

| Profil | Durée | Quand et pour quoi |
|---|---|---|
| `smoke` | 30 s | À chaque PR dans la CI, invariants exacts et solutions connues sur petite grille |
| `rapide` | 5 min | Avant de pousser une modification de physique, cas analytiques sur grille grossière |
| `standard` | 45 min | Chaque jour où le moteur a changé, convergence, positivité, équilibres et premières mesures |
| `logiciel` | 15 min | Avec `standard` et avant fusion d'une PR d'interface ou d'API, parcours complet, comparaison commande et API, navigateur et nettoyage |
| `usage` | 30 à 90 min | À chaque modification d'un parcours de référence et avant la fin d'une phase livrant un écran |
| `etendu` | Plusieurs heures | Avant une porte de phase ou un chiffre publié, bancs expérimentaux, grilles fines et cas réel |
| `campagne` | Plusieurs jours | Sur décision du pilote inscrite au plan, avec manifeste et budget de calcul |

### Cas, seuils et preuves

Un seul programme découvre les cas. Chaque fichier `validation/cases/<id>/case.toml`
décrit la famille de preuve, la classe, le profil minimal, la référence et son empreinte,
la métrique, le seuil justifié, la fiche du modèle et l'état de vérification. Pour le corpus
hors Git, un manifeste donne l'adresse, la licence et l'empreinte de chaque fichier.

- Un cas **non négociable** en échec bloque le passage selon les [conventions](plans/conventions.md).
  Un cas **pré-enregistré** peut échouer si le résultat est conservé et expliqué dans les limites.
- Les références et seuils sont indépendants du moteur, fixés avant l'exécution par
  configuration du schéma. Chaque famille de contrôles doit refuser un témoin volontairement faux.
- Tout changement de seuil exige une justification écrite, l'accord du contradicteur,
  une PR distincte de celle qui fait passer le cas et une mention en clôture.
- Le rapport donne le commit, l'empreinte du moteur, les outils, la machine, le nombre de fils
  puis le verdict, la métrique, le seuil et la durée de chaque cas. Remplacer le dernier
  rapport à chemin fixe sous `validation/reports/` à chaque rejeu. Versionner `standard`.
  Conserver séparément et sans réécriture les échecs significatifs et les preuves publiées
  ou de porte (`validation/reports/gates/<phase>/`). Chaque chiffre publié renvoie au rapport
  `etendu` dont le contrôle documentaire vérifiera la présence et le succès du cas.
- L'agent d'exécution rejoue les profils requis sur la machine de référence, depuis un
  clone propre avant chaque porte. Un échec de `standard` ouvre un ticket unique et
  suspend les fusions du moteur jusqu'à correction.

## Tests d'usage et revues par des agents

Le protocole est défini avant le code de l'écran. Il sera exécuté en local. L'agent produit
écrit les missions et les seuils sans tester. Le développeur s'appuie sur le catalogue
et les maquettes, sans modifier les missions ni consulter la réserve. L'agent d'exécution
rétablit l'état initial, lance les passes, calcule les mesures et trie les constats sans
corriger l'interface.

### Missions et mesures

Les [six profils de conception](design/personas.md) éclairent les choix d'écran.
Pour les tests, prévoir trois rôles sous `validation/usage/personas/` (ingénieur d'études
qui découvre l'outil, ingénieur de sûreté pressé, curieux qui vient du README).
Chaque `validation/usage/missions/<id>.toml` fixe le rôle, le point de départ, la tâche
dans les mots du métier, les questions de lecture, la réussite vérifiable par programme,
le chemin de référence et les budgets de temps et d'actions. Garder un tiers des missions
hors dépôt dans `conception/usage-reserve/` jusqu'à la porte, puis les intégrer et
renouveler la réserve.

Chaque passe commence en session neuve. Le testeur reçoit son rôle, sa mission et un
navigateur piloté par captures, clics et frappes, sans accès au dépôt, au code, aux
maquettes, au catalogue ou aux essais précédents. Prévoir deux fournisseurs au moins
et un petit modèle, trois passes par mission et par modèle, cinquante passes au plus
par exécution. Le [repli V4](plans/conventions.md) doit être signalé.

| Mesure | Verdict |
|---|---|
| Parcours de référence | Au moins deux réussites sur trois pour chacun des deux fournisseurs. Vérifier par programme le calcul terminé et son archive en partant du seul README. |
| Lecture du résultat | Aucune erreur admise. Comparer à l'archive à la tolérance fixée, vérifier la variante la plus défavorable et la détection d'un calcul non convergé. |
| Erreurs | Aucune erreur de console non traitée. Relever les messages, clics sans effet, requêtes en échec et la reprise après un fichier de terrain invalide. |
| Abandon | Compter un budget épuisé comme un échec. La durée du premier écran à la réussite reste indicative. |
| Difficulté | Relever les actions (repère de deux fois le chemin de référence), retours, annulations, écrans revus trois fois, recours à l'aide, doutes et échecs propres au petit modèle. |

Le parcours et la lecture sont non négociables. Une erreur de console non traitée
est interdite et un abandon vaut échec. Pré-enregistrer les autres erreurs observées,
les hésitations, les actions et l'écart du petit modèle. Expliquer les écarts. Le contradicteur examine les seuils avant le développement.
Seule une porte permet ensuite de les réviser.

### Traces et limites

Chaque passe conserve les captures à chaque action, un journal horodaté des gestes,
cibles et intentions, les journaux de console et réseau, l'état final et les versions
(commit, fournisseur, modèle, navigateur et moteur de rendu). Le testeur note aussitôt
ses interprétations, hésitations et mots incompris. Classer chaque constat comme bloquant,
gênant ou mineur. Un constat commun à deux fournisseurs est solide. Rejouer après correction
en sessions neuves.

Remplacer la synthèse versionnée `validation/reports/usage.md` à chaque exécution.
Hors Git, conserver les traces compressées de la dernière exécution et de chaque porte,
avec empreintes citées dans le rapport. Seules les traces périmées partent au nettoyage.
À partir de D6, appliquer ce protocole au bureau Linux. Sous Windows, vérifier seulement
l'installation et le lancement sur GitHub.

Ces essais montrent si un parcours est faisable et si un résultat est lu correctement.
Ils ne mesurent ni le besoin réel, ni la confiance, la fatigue, les habitudes, l'esthétique
ou la fluidité ressentie. Les modèles peuvent partager les mêmes angles morts. Tout retour
d'un utilisateur réel devient une nouvelle mission. Toute communication externe doit préciser que des agents ont mené les essais et par quels moyens.

### Maquettes

Pour chaque écran, contrôler par programme les renvois au catalogue et au parcours,
puis examiner les états et les valeurs préremplies. Deux relecteurs indépendants de
deux fournisseurs examinent les captures, chacun avec son rôle. Ils jugent le repérage,
les termes du métier, le retour d'état, la prévention des erreurs et la visibilité
de la qualité et des limites. Comparer le premier clic à la zone attendue et mesurer
contrastes, taille des cibles et tenue à plusieurs tailles de fenêtre.
Trois itérations au plus par vague. Clore sans constat bloquant et lister ceux qui restent.
Les maquettes navigables iront dans `docs/design/`. Les remarques éventuelles du porteur
passent en tête de l'itération suivante.

### Lecture du README

À partir de la fin de R-D2, pour chaque PR modifiant le README et à chaque porte dès R0,
faire lire le seul README par trois sessions neuves isolées (deux fournisseurs et un petit
modèle). L'agent produit fixe les idées et réponses attendues avant la lecture. Chaque
lecteur résume en cinq phrases l'usage, le public et les limites, répond à dix questions,
relève les mots incompris ou définis trop tard et, dès D0, suit « Essayer » dans un
environnement vierge. Un juge distinct de l'auteur compare à la grille.

Exiger par lecteur au moins huit bonnes réponses sur dix, aucun contresens, aucun terme
contrôlé sans définition, et une installation et une première étude effectivement
réussies dès qu'elles existent. La liste de termes et le contrôle de longueur des phrases
viendront en R0. La connaissance du métier par un modèle peut masquer une difficulté
pour un lecteur non spécialiste.

## Nettoyage

Suivre la [cadence commune](plans/conventions.md#6-nettoyage) et les
[emplacements réservés](architecture/adr/0004-etiquette-du-projet.md).
Actualiser les références avec `git fetch --prune origin` avant le bilan de phase.
Lister avec `scripts/clean.sh lot <identifiant>` ou `scripts/clean.sh phase`, puis
ajouter `--apply` pour appliquer. Joindre le compte rendu à la PR ou à la clôture.
L'estimation d'espace rendu ne couvre que les fichiers mesurés. Justifier chaque reste.

Une branche de lot part quand sa fusion dans `main` sur `origin` est prouvée par
ascendance. Une branche sans commit propre, même tout juste créée, compte donc pour
fusionnée. Une fusion par écrasement ne laisse pas d'ascendance : la branche et son
espace de travail restent en place, signalés, et se retirent à la main après contrôle
de la PR.

Lancer `phase --apply` en fin de phase seulement, quand aucun lot n'est en cours :
cette portée retire aussi les objets Docker étiquetés et les branches de lot sans
commit propre. Le listage de phase signale sans y toucher les espaces de travail hors
de `.work/worktrees/<lot>/` et les dossiers inconnus de `.work/`, comme le clone de porte.

Le témoin local de la CI utilise un dépôt d'essai et simule Docker. Il vérifie la
survie du travail modifié, des preuves, d'un fichier externe et d'un processus non
inscrit. En complément, lancer `scripts/tests/docker.sh` sur la machine de référence
avec Docker et l'image locale `alpine:3`. Le témoin crée deux conteneurs hors réseau,
vérifie que seul le conteneur étiqueté disparaît et retire le second à la fin.
Le profil `logiciel` reprendra ces vérifications en D0.

Pour un essai poussé sur GitHub, `scripts/clean.sh phase --trial e7-ci` liste la branche
`essai/e7-ci`, les caches rattachés à cette branche et les artefacts de ses exécutions. Rien n'est
supprimé sans `--apply`. Il faut `gh` et `GH_TOKEN` dans l'environnement. Avec `--trial`, seul cet
essai est traité : ni fichiers locaux, ni branches de lots, ni Docker. Le script lit la liste des
caches et artefacts du dépôt, puis ne retient que ceux de l'essai. Cette portée est plus étroite que
la [convention de nettoyage](plans/conventions.md#6-nettoyage) : ceux des autres branches restent en place.

Le script s'abstient si une PR est ouverte, si une exécution est en cours ou si une réponse est
inattendue. Il refait ce contrôle juste avant chaque suppression. Une PR ou une exécution lancée entre
ce contrôle et la requête de suppression, le plus souvent quelques secondes, n'est pas vue. Une poussée
dans cet intervalle est protégée : la branche n'est supprimée que si son commit est celui du listage.
Ne pas relancer un essai pendant son nettoyage.

GitHub efface un cache resté sept jours sans accès. Les artefacts hors version expireront après sept jours.
