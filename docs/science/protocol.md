# Protocole de validation

Ce document dit comment HydroFlow prouve qu'il calcule juste : quelles preuves existent, comment leurs seuils sont fixés, ce qui se passe quand un cas échoue et qui vérifie. Il s'applique avant même que le moteur existe : les cas, leurs références et leurs seuils sont écrits sans lui, puis le moteur est jugé sur eux. La liste des cas et leur état se lisent dans la [matrice de validation](validation.md), générée par programme.

> Vérification : rédigé par un agent (Claude Opus) le 29 décembre 2026, lot R-B1, d'après le plan de la phase R0 et le cahier des charges du lot ; sections 3, 5, 9 et 10 reprises par le fil science (Claude Fable) après la première relecture du contradicteur (Codex, gpt-6.2-sol), qui avait refusé son accord sur cinq points. Les réponses à la troisième relecture contradictoire portent sur la convergence, la provenance des pièces et les contrôles de format. L'accord écrit figure dans la PR lorsqu'il est obtenu.

## 1. Un cas est une donnée

Un cas de validation est un dossier `validation/cases/<id>/` qui contient un fichier `case.toml`, pas du code. Un seul exécutable, `xtask`, découvre les cas, contrôle qu'ils sont complets, tient le verrou des preuves, génère la matrice et écrit le rapport d'un profil. Il ne lie jamais le moteur : à partir du démonstrateur D1, il le lancera par sa ligne de commande, en sous-processus. Tant que le moteur n'existe pas, aucun cas n'a de verdict calculé.

Le point d'entrée est `scripts/validate.sh <profil> [--case <id>] [--list]`. Les profils des cas sont, du plus court au plus long, `smoke`, `rapide`, `standard`, `etendu` et `campagne`. Un cas déclare son profil minimal : il tourne dans ce profil et dans tous les suivants. Les durées cibles des profils sont décrites dans `docs/testing.md`. Avec Cargo et Python 3, le script calcule l'empreinte des entrées de compilation de `xtask`, demande sa compilation à Cargo et vérifie que le binaire porte cette empreinte. Les dates de modification des sources ne suffisent donc pas à valider un binaire. Sans Cargo, le script peut utiliser un binaire existant avec un avertissement, hors preuve de porte. Les commandes de l'exécutable sont les suivantes :

| Commande | Effet |
|---|---|
| `xtask [--root <chemin> --no-git] <commande>` | Désigne la racine d'une archive hors git ; sans cette option, la racine est celle du worktree git |
| `xtask list [--profile <p>] [--json]` | Liste les cas ; rend 2 si un `case.toml` est illisible |
| `xtask check [--allow-empty]` | Contrôle tous les cas et le verrou des preuves ; rend 1 au premier défaut, et aussi quand aucun cas n'est trouvé, sauf avec `--allow-empty` |
| `xtask lock` | Écrit le verrou `validation/cases.lock` après un contrôle sans défaut |
| `xtask matrix [--check] [--allow-empty]` | Fait d'abord `check`, puis génère `docs/science/validation.md` ou, avec `--check`, vérifie qu'il est à jour |
| `xtask run <profil> [--case <id>] [--allow-empty]` | Fait d'abord `check`, puis écrit le rapport du profil |

Un défaut de structure du corpus est une erreur de code 2 pour toutes les commandes : `validation/cases` remplacé par un fichier, lien symbolique, dossier de cas sans `case.toml`, fichier isolé dans `validation/cases`. La racine du dépôt est celle du worktree git (`git rev-parse --show-toplevel`) et doit contenir `docs/PRODUCT.md` et `validation/` ; hors git, elle se donne par `--root <chemin> --no-git`, et la sortie dit alors que le suivi git n'est pas contrôlé. Dans un worktree Git, le `case.toml` d'un cas prêt, ses références locales, sa fiche de modèle, la bibliographie, le manifeste des données s'il est cité, et le verrou doivent être suivis dans l'index. Une intention d'ajout est insuffisante. Le clone propre de la porte contrôle les octets du commit. Les fichiers produits (matrice, verrou, rapports) sont lus et écrits sans suivre de lien symbolique. L'écriture crée exclusivement un fichier temporaire dans le même dossier, puis le renomme. Une sortie réécrite ne peut servir de référence locale ni de fiche de modèle.

Le fichier `case.toml` porte : la famille de preuve, la classe, le profil minimal, l'état, la fiche de modèle concernée, les capacités du moteur requises, les paramètres du cas, la référence et les empreintes de ses fichiers, les métriques avec leurs seuils par configuration du schéma (ordre 1, puis ordre 2), et la ligne de vérification. Les noms de champs et les valeurs d'énumération sont en anglais ; les titres, justifications et commentaires sont en français. Un champ inconnu est refusé, pour qu'une faute de frappe ne passe pas pour un champ absent. Les textes rendus dans la matrice tiennent sur une ligne, aucun tiret cadratin n'est admis dans le fichier, et les chemins et empreintes ont une seule forme canonique : chemin relatif depuis la racine avec `/`, sans `./`, `..` ni `//` ; empreinte de 64 caractères hexadécimaux en minuscules.

Les champs propres à ce format sont les suivants :

- `[setup]` : paramètres physiques et numériques du cas (par exemple `manning`, `final_time_s`, `domain_m`, `cells`, `cfl`), en scalaires ou en tableaux de scalaires. Ils sont fixés avant tout calcul et font partie du contenu verrouillé.
- `[setup]` ne contient pas de chaîne vide. Ses valeurs ne sont pas interprétées par l'exécutable : leur sens physique relève de la relecture.
- `reference.files` : `{ path, sha256 }` pour un fichier suivi par Git, qui doit être un vrai fichier non vide sous la racine, sans lien symbolique ; `{ manifest, path }` pour un fichier d'un jeu de `data/manifest.toml`, dont l'empreinte est contrôlée par `scripts/fetch_data.sh --check`. Le manifeste doit porter `schema_version = 1`, avec des identifiants de jeu uniques et des chemins uniques dans chaque jeu. L'empreinte déclarée pour le fichier entre au verrou.
- `reference.source` : clé de la bibliographie. Dans `docs/science/bibliography.md`, elle doit être le titre d'une entrée, de la forme ``#### `cle` ``, ou la première cellule d'une ligne de données d'un tableau Markdown avec en-tête et séparateur, sous la forme ``| `cle` |``. Les commentaires et les blocs de code sont exclus.
- `[[metric]]` : un `name` en forme d'identifiant, et un `kind` qui fixe ses champs propres. `norm` porte `quantity` et `norm` (`l1`, `l2`, `linf`) ; `order` y ajoute `grids`, au moins trois nombres de mailles strictement croissants ; `scalar` porte `observable` et, s'il y a une cible, `target`, le seuil portant alors sur l'écart absolu à la cible ; `probe` porte `probe`, `quantity`, `file` (un fichier de `reference.files`), `column` et `uncertainty` ; `envelope` porte `quantity`, `lower` et `upper`, deux fichiers distincts de `reference.files`. Chacun des champs `file`, `lower` et `upper` désigne une seule entrée. Les grandeurs (`quantity`) sont `depth`, `surface`, `discharge`, `discharge-x`, `discharge-y`, `velocity` et `time`. Un champ propre à un autre type est refusé.
- `[verification]` : `by`, `model`, `date` (AAAA-MM-JJ) et `covers`, liste de ce qui a été vérifié parmi `format`, `reference`, `thresholds` et `parameters`.

Chaque famille impose la nature de sa référence et la base de ses seuils, quel que soit l'état du cas :

| Famille | Référence | Bases des seuils | Sorte de seuil |
|---|---|---|---|
| `exact-invariant` | `exact` | `floating-point` | `max` seulement |
| `convergence-order` | `analytic` ou `exact` | `theory`, `oracle`, `third-party` | au moins une métrique `order` avec un seuil `min` d'ordre 1 de base `theory` pour un cas prêt |
| `error-level` | `analytic`, `oracle` ou `third-party` | `oracle`, `third-party` | `max` seulement |
| `measurement` | `measurement` | `measurement-uncertainty`, `intercode-spread` | libre |
| `intercode-envelope` | `third-party` | `intercode-spread` | libre, avec au moins une métrique `envelope` |
| `regression` | `engine-archive` | `engine-archive` | libre |

Une métrique `order` a pour unité `1`. Tout seuil est un `min` strictement positif, de base `theory`. La justification cite la source de la borne dans la bibliographie. L'oracle apporte un contrôle indépendant de la série. `grids` donne au moins trois nombres de mailles par axe raffiné, sur une longueur physique fixe. En 2D, utiliser le même facteur de raffinement sur les axes raffinés et conserver le rapport des pas sur ces axes. Dans une bande 1D extrudée, le nombre de mailles longitudinales définit le raffinement. Le calcul conserve la même configuration, la même norme, la même solution de référence et le même instant physique. Pour une mesure d'ordre à CFL fixé, raffiner le pas de temps avec le pas d'espace et raccourcir le dernier pas pour atteindre cet instant. Pour isoler l'ordre spatial, prescrire et vérifier avant le rejeu une résolution temporelle qui rend son erreur négligeable.

Pour chaque couple de grilles voisines `n_i < n_j`, calculer `log(E_i/E_j) / log(n_j/n_i)`. La métrique retient le minimum de toutes les pentes et le rapport conserve chaque erreur et chaque pente. Une erreur nulle, négative ou non finie invalide la série. Pour un point fixe exact, utiliser une métrique d'invariant. Un seuil `max` borne un écart positif ou nul, et un `min` ne dépasse jamais le `max` de la même configuration.

Pour une sonde locale, le fichier est un CSV UTF-8 avec une ligne par observation. L'en-tête est le premier enregistrement après les éventuelles lignes blanches ou commentaires introduits par `#`. Le nom de la colonne est unique, la colonne comporte au moins une mesure et ses valeurs sont des nombres finis. Le cas ou sa référence verrouillée donne la position de la sonde, les unités, l'origine des temps et la convention d'incertitude. Pour une enveloppe locale, les deux CSV ont le même en-tête (abscisse, valeur) et les mêmes abscisses strictement croissantes. À chaque abscisse, les valeurs sont finies et la borne basse est inférieure ou égale à la borne haute. Quand une pièce est hors Git, vérifier le format, la colonne ou l'alignement sur les données du cache en plus des empreintes, et conserver la sortie de ces contrôles avec la preuve de porte.

Pour une métrique `scalar` qui localise un phénomène, comme la position d'un ressaut ou d'un front, la méthode de localisation (critère, section, instant ou régime stationnaire) s'écrit dans `description`, et ses paramètres numériques dans `[setup]`.

## 2. Les six familles de preuve

| Famille (`family`) | Ce qu'elle prouve | Exemple |
|---|---|---|
| `exact-invariant` | Une propriété que la solution exacte du schéma respecte sans erreur de discrétisation : repos, conservation du volume, symétrie | Un lac au repos sur fond variable reste au repos |
| `convergence-order` | Que l'erreur décroît avec la taille des mailles au rythme que la théorie du schéma annonce | Ordre observé sur une solution analytique régulière |
| `error-level` | Que l'erreur sur une solution connue, à maillage fixé, reste au niveau d'un calcul de référence indépendant | Rupture de barrage sur fond mouillé |
| `measurement` | Que le modèle reproduit des mesures publiées de laboratoire ou de terrain, dans leur incertitude | Banc expérimental avec fichiers de mesure |
| `intercode-envelope` | Que le résultat reste dans l'enveloppe publiée de plusieurs codes reconnus sur le même cas | Cas de comparaison entre codes |
| `regression` | Que le résultat ne change pas sans raison d'une version du moteur à la suivante | Résultat archivé du moteur |

## 3. Les deux classes et l'échec d'un cas

Un cas **non négociable** (`non-negotiable`) en échec bloque : la fusion qui le fait échouer n'a pas lieu, et une phase ne franchit pas sa porte tant qu'il échoue. Les invariants exacts et les ordres de convergence sont toujours non négociables, parce qu'un schéma correct les respecte par construction. À une porte, la suite est celle des [conventions](../plans/conventions.md), section 3 : une boîte de correction, renouvelée une fois ; ensuite tout ce qui dépend du cas s'arrête, le pilote le signale au porteur du projet, et aucun seuil n'est déplacé pour repartir.

Un cas **pré-enregistré** (`pre-registered`) peut échouer sans bloquer, à deux conditions : le résultat est conservé, et l'écart est expliqué dans `docs/science/limits.md`. Les cas à mesures et les enveloppes entre codes sont toujours pré-enregistrés, parce que l'écart vient aussi des données et des autres codes. Pour les niveaux d'erreur et la non-régression, la classe est choisie cas par cas et le contradicteur relit ce choix.

L'exécutable refuse toute combinaison de famille et de classe contraire à ces règles. Un échec significatif se conserve, sous `validation/reports/gates/<phase>/` quand il concerne une porte. Un échec du profil `standard`, quelle que soit la classe du cas, ouvre un ticket unique et suspend les fusions du moteur jusqu'à sa correction, conformément aux [vérifications](../testing.md#cas-seuils-et-preuves).

Une porte de phase ne passe que si quatre conditions sont réunies (conventions, section 3) : les preuves sont des artefacts produits par des programmes ; les profils exigés ont été rejoués depuis un clone propre, sur la machine de référence ; le contradicteur n'a plus d'objection bloquante écrite ; le nettoyage de fin de phase est fait et son compte rendu est joint. Avant le rejeu, exécuter `scripts/fetch_data.sh --check` avec les identifiants des jeux utilisés par les cas prêts du profil. Conserver son résultat réussi et les contrôles de contenu à côté du JSON du profil, avec le commit et l'empreinte du verrou. Pour le binaire de validation, passer par `scripts/validate.sh` et exiger `xtask_build_inputs_verified = true` dans le JSON. Un chiffre publié hors du dépôt renvoie au rapport du profil `etendu` dans lequel le cas a réussi.

## 4. Les trois états d'un cas

- `draft` : le cas est listé et ses champs présents sont contrôlés, mais ses seuils et ses empreintes peuvent manquer. Il ne compte dans aucun verdict, et la matrice affiche « à fixer » à la place de ses seuils.
- `ready` : le cas est complet. Chaque métrique a au moins un seuil d'ordre 1 justifié ; chaque fichier de référence suivi existe sous la racine, non vide, et son empreinte SHA-256 est égale à celle écrite ; chaque fichier hors Git figure, avec une empreinte bien formée, dans `data/manifest.toml`, qui doit exister ; la fiche de modèle existe et n'est pas vide ; la source figure dans la bibliographie pour un ordre de convergence ou une référence autre que `exact` ; la table `[setup]` est remplie, sauf pour un invariant exact ; seule une référence `exact` d'un invariant exact peut n'avoir aucun fichier ; la ligne de vérification est remplie et `covers` nomme les quatre points ; la famille est cohérente avec la classe, la référence et les seuils.
- Verrou des preuves : `validation/cases.lock`, fichier suivi, donne l'empreinte SHA-256 du `case.toml` de chaque cas prêt et de chacun de ses fichiers de référence suivis. `xtask lock` l'écrit et `xtask check` échoue si un cas prêt en diffère ou n'y figure pas. Il porte aussi, pour chaque fichier hors Git d'un cas prêt, l'empreinte déclarée par le manifeste sous le chemin `manifest:<jeu>/<chemin>`. Le verrou existe toujours dans le dépôt, avec son seul en-tête quand aucun cas n'est prêt : son absence fait échouer `check`. Toute modification d'un cas prêt (seuil, cible, grille, paramètre, référence) est ainsi visible dans la PR, et suit la règle de changement d'un seuil (section 9).
- `retired` : le cas est gardé pour l'histoire, avec la raison de son retrait dans le champ `retired_reason`. Il n'est plus exécuté et la matrice le liste à part.

## 5. Règle des seuils

Chaque seuil est fixé par sa famille, avant tout résultat du moteur, et porte une justification écrite et une base (`basis`) :

1. **Invariants exacts** (`floating-point`) : le seuil découle de l'arithmétique flottante, c'est-à-dire de la précision machine multipliée par un facteur écrit qui tient compte de la taille du calcul.
2. **Ordres de convergence** (`theory`) : le seuil est un minimum déduit de l'ordre théorique du schéma, avec une borne sourcée dans la bibliographie.
3. **Niveaux d'erreur** (`oracle`, `third-party`) : le seuil vient de l'erreur obtenue, à maillage égal, par le prototype d'oracle et par le code tiers, augmentée d'une marge écrite.
4. **Mesures et enveloppes** (`measurement-uncertainty`, `intercode-spread`) : le seuil vient de l'incertitude de mesure publiée et de la dispersion publiée entre codes.
5. **Non-régression** (`engine-archive`) : le seuil est serré et distinct des seuils scientifiques (section 8).

Les paramètres physiques d'un cas (coefficient de frottement, géométrie, conditions aux limites) sont pris dans la littérature, avec leur source, et figés dans la table `[setup]` du cas **avant tout calcul**, y compris les calculs des seuils. Ils ne sont jamais ajustés, quelle que soit la raison invoquée après avoir vu un résultat : corriger un paramètre suit la procédure de la section 9. Les chiffres des seuils ne figurent pas dans ce protocole : ils sont calculés par programme selon la règle de leur famille (pour les niveaux d'erreur, à partir des sorties de l'oracle et du code tiers), écrits dans chaque `case.toml` par le lot R-B2, et la matrice les reprend. Un seuil de niveau d'erreur n'est retenu que si une variante volontairement dégradée de l'oracle le franchit : un seuil que rien ne fait échouer ne prouve rien.

Un seuil `max` borne une erreur par le haut ; un seuil `min` borne une grandeur par le bas, comme un ordre de convergence observé.

## 6. Témoins négatifs

Chaque contrôle est d'abord essayé sur une entrée volontairement fausse, et doit échouer : formule altérée pour un programme de résidu, bilan déséquilibré pour un contrôle de conservation, empreinte fausse pour une référence. Un contrôle qui ne sait pas échouer ne prouve rien.

L'exécutable des cas porte ses propres témoins dans ses tests, sur des dépôts jetables créés par le test : un cas `ready` sans seuil est refusé (`temoin_cas_ready_sans_seuil_refuse`), et un cas `ready` dont un fichier de référence n'a pas la bonne empreinte est refusé (`temoin_cas_ready_empreinte_fausse_refuse`). Chaque autre règle du format a aussi un test qui la fait échouer. Ces témoins ne vivent jamais dans `validation/cases/`.

## 7. Forme des rapports

Le rapport d'un profil est écrit à un chemin fixe, `validation/reports/<profil>.json`, et remplacé à chaque rejeu. Il donne la version du format, le profil, le filtre demandé (`null` pour un profil complet), le commit, l'indication d'un arbre de travail modifié par rapport à ce commit (`worktree_dirty`, nulle hors git), l'empreinte du verrou des preuves (`lock_sha256`), l'empreinte du moteur (nulle tant qu'il n'y a pas de moteur), la chaîne d'outils, la machine (modèle de processeur et nombre de fils) et la date UTC. Pour chaque cas, il donne l'identifiant, l'état, le verdict, les métriques mesurées, les seuils et la durée. Sans moteur, un cas prêt porte le verdict `waiting-engine` et un brouillon le verdict `draft-not-counted`, puisqu'il ne compte dans aucun verdict.

Le rapport indique l'empreinte des entrées de compilation (`xtask_build_inputs_sha256`, nulle pour une compilation directe sans empreinte) et le résultat de la vérification par le script (`xtask_build_inputs_verified`, faux lors du repli sans Cargo). Le résultat du contrôle de cache est conservé séparément pour les jeux publiés cités dans la preuve.

Un rejeu limité à un cas (`--case <id>`) écrit `validation/reports/partial/<profil>--<id>.json`, avec le filtre dans le rapport, et ne remplace jamais le rapport complet du profil.

Le rapport du profil `standard` est versionné. Les preuves d'une porte de phase et les échecs significatifs sont conservés à part, sous `validation/reports/gates/<phase>/`, et ne sont jamais réécrits. Tout chiffre cité dans un document renvoie au rapport qui le porte.

## 8. Créer une référence de non-régression

Une référence de non-régression est un résultat du moteur. Elle ne peut donc être créée qu'à partir du démonstrateur D1, selon cette procédure :

1. Le cas scientifique correspondant passe d'abord ses seuils scientifiques, sur un commit identifié.
2. Le résultat du moteur est archivé sous `validation/references/`, avec son empreinte SHA-256, le commit et la configuration qui l'ont produit.
3. Le cas de non-régression porte `family = "regression"` et `reference.kind = "engine-archive"`. Son seuil est serré, de base `engine-archive`, et distinct des seuils scientifiques : il détecte un changement, il ne dit pas si le résultat est juste.
4. Le contradicteur donne son accord écrit dans la PR qui crée la référence.

## 9. Changer la définition d'une preuve

La définition d'une preuve est tout ce qui décide du verdict d'un cas prêt : ses seuils, mais aussi sa référence, ses métriques, sa cible, sa grille, son instant d'évaluation, ses conditions aux limites et ses paramètres physiques. Changer l'un de ces éléments a le même effet que déplacer un seuil. Rien de tout cela ne se modifie pour faire passer un cas, et tout changement exige les cinq conditions suivantes :

1. une justification écrite, qui dit ce qui était faux dans l'ancienne définition et d'où vient la nouvelle ;
2. une comparaison avant et après : le verdict et les métriques du cas avec l'ancienne puis la nouvelle définition, sur un commit du moteur identifié, par un rejeu conservé. Avant le moteur, conserver les entrées, références, sorties d'oracle et de code tiers pertinentes, ainsi que les témoins négatifs, pour les deux définitions, avec leurs versions et dates antérieures au premier résultat du moteur ;
3. l'accord écrit du contradicteur ;
4. une PR distincte de celle qui fait passer le cas, et qui ne touche pas au moteur ;
5. une mention dans la clôture de la phase.

Le verrou `validation/cases.lock` rend ces changements visibles : il porte l'empreinte du `case.toml` de chaque cas prêt et de ses fichiers de référence, `xtask check` échoue dès qu'un cas prêt s'en écarte, et seule la commande `xtask lock` le met à jour. Une PR qui modifie le verrou est donc une PR qui change une preuve, y compris quand elle en retire une ligne : rétrograder un cas prêt à l'état de brouillon ou le supprimer suit la même procédure. Le verrou existe toujours dans le dépôt, même sans cas prêt. Ce que le verrou ne voit pas, parce que ce n'est pas dans le cas, reste sous la garde de la relecture : une valeur citée dans une fiche de modèle ne fait pas foi contre la table `[setup]` du cas.

## 10. Qui vérifie, et comment

La vérification est faite par des agents, pas par un relecteur humain. Comme deux agents du même modèle peuvent partager la même erreur, quatre moyens indépendants du modèle qui écrit remplacent la relecture :

- **Calcul, pas lecture** : chaque solution analytique est injectée dans les équations par un programme, et son résidu est contrôlé. Ce programme de résidu est écrit par le second fournisseur, d'après l'article d'origine et non d'après la fiche de modèle ni d'après le module de référence qu'il contrôle : sinon une même erreur de recopie donnerait un résidu nul. Il réécrit la formule, la confronte au module, puis contrôle le résidu et les relations de saut ; il vit sous `validation/references/residuals/`.
- **Code tiers exécuté** : un code ouvert reconnu tourne en local dans une image figée, sans jamais être lu ni lié, et fournit les niveaux d'erreur attendus. Il reproduit d'abord un cas publié par ses propres auteurs.
- **Second fournisseur de modèles** : l'oracle, les programmes de résidu, la relecture des équations, le challenge des seuils et l'accord sur les fusions sont confiés à un agent d'un autre fournisseur, le contradicteur. Quand ce fournisseur n'est pas disponible, appliquer le repli des conventions (section 5.4) dans son ordre : après les tentatives prévues, essayer un autre fournisseur avant un autre modèle du fournisseur de l'auteur. Inscrire « second fournisseur : non disponible » sur la ligne d'accord, le signaler au porteur, et refaire la relecture dès qu'un second fournisseur répond. Consigner ce rejeu dans la clôture.
- **Mesures publiées** : les cas réels et de laboratoire utilisent des fichiers publiés, avec licence et empreinte ; aucune valeur n'est lue sur une figure par un modèle.

Chaque cas et chaque fiche de modèle porte une ligne de vérification : par qui, avec quel modèle, quand et sur quoi. Dans `case.toml`, ce sont les champs `by`, `model`, `date` (AAAA-MM-JJ) et `covers` du bloc `[verification]` ; un cas prêt doit couvrir le format, la référence, les seuils et les paramètres. Tout document de résultats dit en clair que la vérification a été faite par des agents, et par quels moyens.

Ce dispositif ne remplace pas le jugement d'un hydraulicien sur ce qui compte pour un métier. Si ce jugement arrive un jour d'un utilisateur réel, il entre sous forme de nouveaux cas.
