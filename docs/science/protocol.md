# Protocole de validation

Ce document dit comment HydroFlow prouve qu'il calcule juste : quelles preuves existent, comment leurs seuils sont fixés, ce qui se passe quand un cas échoue et qui vérifie. Il s'applique avant même que le moteur existe : les cas, leurs références et leurs seuils sont écrits sans lui, puis le moteur est jugé sur eux. La liste des cas et leur état se lisent dans la [matrice de validation](validation.md), générée par programme.

> Vérification : rédigé par un agent (modèle : Claude Opus) le 29 décembre 2026, lot R-B1, d'après le plan de la phase R0 et le cahier des charges du lot. Reste à relire par le contradicteur.

## 1. Un cas est une donnée

Un cas de validation est un dossier `validation/cases/<id>/` qui contient un fichier `case.toml`, pas du code. Un seul exécutable, `xtask`, découvre les cas, contrôle qu'ils sont complets, génère la matrice et écrit le rapport d'un profil. Il ne lie jamais le moteur : à partir du démonstrateur D1, il le lancera par sa ligne de commande, en sous-processus. Tant que le moteur n'existe pas, chaque cas est rapporté au verdict « en attente du moteur ».

Le point d'entrée est `scripts/validate.sh <profil> [--case <id>] [--list]`. Les profils des cas sont, du plus court au plus long, `smoke`, `rapide`, `standard`, `etendu` et `campagne`. Un cas déclare son profil minimal : il tourne dans ce profil et dans tous les suivants. Les durées cibles des profils sont décrites dans `docs/testing.md`.

Le fichier `case.toml` porte : la famille de preuve, la classe, le profil minimal, l'état, la fiche de modèle concernée, les capacités du moteur requises, la référence et les empreintes de ses fichiers, les métriques avec leurs seuils par configuration du schéma (ordre 1, puis ordre 2), et la ligne de vérification. Les noms de champs et les valeurs d'énumération sont en anglais ; les titres, justifications et commentaires sont en français. Un champ inconnu est refusé, pour qu'une faute de frappe ne passe pas pour un champ absent.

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

Un cas **non négociable** (`non-negotiable`) en échec bloque : la fusion qui le fait échouer n'a pas lieu, et une phase ne franchit pas sa porte tant qu'il échoue. Les invariants exacts et les ordres de convergence sont toujours non négociables, parce qu'un schéma correct les respecte par construction.

Un cas **pré-enregistré** (`pre-registered`) peut échouer sans bloquer, à deux conditions : le résultat est conservé, et l'écart est expliqué dans `docs/science/limits.md`. Les cas à mesures et les enveloppes entre codes sont toujours pré-enregistrés, parce que l'écart vient aussi des données et des autres codes. Pour les niveaux d'erreur et la non-régression, la classe est choisie cas par cas et le contradicteur relit ce choix.

L'exécutable refuse toute combinaison de famille et de classe contraire à ces règles. Un échec significatif se conserve, sous `validation/reports/gates/<phase>/` quand il concerne une porte.

## 4. Les trois états d'un cas

- `draft` : le cas est listé et ses champs présents sont contrôlés, mais ses seuils et ses empreintes peuvent manquer. Il ne compte dans aucun verdict, et la matrice affiche « à fixer » à la place de ses seuils.
- `ready` : le cas est complet. Chaque métrique a au moins un seuil d'ordre 1 justifié, chaque fichier de référence existe et son empreinte SHA-256 est égale à celle écrite, la fiche de modèle existe, la ligne de vérification est remplie, et la famille est cohérente avec la classe.
- `retired` : le cas est gardé pour l'histoire, avec la raison de son retrait dans le champ `retired_reason`. Il n'est plus exécuté et la matrice le liste à part.

## 5. Règle des seuils

Chaque seuil est fixé par sa famille, avant tout résultat du moteur, et porte une justification écrite et une base (`basis`) :

1. **Invariants exacts** (`floating-point`) : le seuil découle de l'arithmétique flottante, c'est-à-dire de la précision machine multipliée par un facteur écrit qui tient compte de la taille du calcul.
2. **Ordres de convergence** (`theory`) : le seuil est un minimum déduit de l'ordre théorique du schéma, avec une borne sourcée dans la bibliographie.
3. **Niveaux d'erreur** (`oracle`, `third-party`) : le seuil vient de l'erreur obtenue, à maillage égal, par le prototype d'oracle et par le code tiers, augmentée d'une marge écrite.
4. **Mesures et enveloppes** (`measurement-uncertainty`, `intercode-spread`) : le seuil vient de l'incertitude de mesure publiée et de la dispersion publiée entre codes.
5. **Non-régression** (`engine-archive`) : le seuil est serré et distinct des seuils scientifiques (section 8).

Les paramètres physiques d'un cas (coefficient de frottement, géométrie, conditions aux limites) sont pris dans la littérature avant tout calcul. Ils ne sont jamais ajustés pour faire passer un cas. Les chiffres des seuils ne figurent pas dans ce protocole : ils sont fixés dans chaque `case.toml` par le lot R-B2, et la matrice les reprend.

Un seuil `max` borne une erreur par le haut ; un seuil `min` borne une grandeur par le bas, comme un ordre de convergence observé.

## 6. Témoins négatifs

Chaque contrôle est d'abord essayé sur une entrée volontairement fausse, et doit échouer : formule altérée pour un programme de résidu, bilan déséquilibré pour un contrôle de conservation, empreinte fausse pour une référence. Un contrôle qui ne sait pas échouer ne prouve rien.

L'exécutable des cas porte ses propres témoins dans ses tests, sur des dépôts jetables créés par le test : un cas `ready` sans seuil est refusé (`temoin_cas_ready_sans_seuil_refuse`), et un cas `ready` dont un fichier de référence n'a pas la bonne empreinte est refusé (`temoin_cas_ready_empreinte_fausse_refuse`). Chaque autre règle du format a aussi un test qui la fait échouer. Ces témoins ne vivent jamais dans `validation/cases/`.

## 7. Forme des rapports

Le rapport d'un profil est écrit à un chemin fixe, `validation/reports/<profil>.json`, et remplacé à chaque rejeu. Il donne la version du format, le commit, l'empreinte du moteur (nulle tant qu'il n'y a pas de moteur), la chaîne d'outils, la machine (modèle de processeur et nombre de fils) et la date UTC. Pour chaque cas, il donne l'identifiant, l'état, le verdict, les métriques mesurées, les seuils et la durée.

Le rapport du profil `standard` est versionné. Les preuves d'une porte de phase et les échecs significatifs sont conservés à part, sous `validation/reports/gates/<phase>/`, et ne sont jamais réécrits. Tout chiffre cité dans un document renvoie au rapport qui le porte.

## 8. Créer une référence de non-régression

Une référence de non-régression est un résultat du moteur. Elle ne peut donc être créée qu'à partir du démonstrateur D1, selon cette procédure :

1. Le cas scientifique correspondant passe d'abord ses seuils scientifiques, sur un commit identifié.
2. Le résultat du moteur est archivé sous `validation/references/`, avec son empreinte SHA-256, le commit et la configuration qui l'ont produit.
3. Le cas de non-régression porte `family = "regression"` et `reference.kind = "engine-archive"`. Son seuil est serré, de base `engine-archive`, et distinct des seuils scientifiques : il détecte un changement, il ne dit pas si le résultat est juste.
4. Le contradicteur donne son accord écrit dans la PR qui crée la référence.

## 9. Changer un seuil

Un seuil ne se déplace pas pour faire passer un cas. Le changer exige les quatre conditions suivantes :

1. une justification écrite, qui dit ce qui était faux dans l'ancien seuil et d'où vient le nouveau ;
2. l'accord écrit du contradicteur ;
3. une PR distincte de celle qui fait passer le cas, et qui ne touche pas au moteur ;
4. une mention dans la clôture de la phase.

## 10. Qui vérifie, et comment

La vérification est faite par des agents, pas par un relecteur humain. Comme deux agents du même modèle peuvent partager la même erreur, quatre moyens indépendants du modèle qui écrit remplacent la relecture :

- **Calcul, pas lecture** : chaque solution analytique est injectée dans les équations par un programme, et son résidu est contrôlé.
- **Code tiers exécuté** : un code ouvert reconnu tourne en local dans une image figée, sans jamais être lu ni lié, et fournit les niveaux d'erreur attendus. Il reproduit d'abord un cas publié par ses propres auteurs.
- **Second fournisseur de modèles** : l'oracle, la relecture des équations, le challenge des seuils et l'accord sur les fusions sont confiés à un agent d'un autre fournisseur, le contradicteur. Quand ce fournisseur n'est pas disponible, le document concerné le dit.
- **Mesures publiées** : les cas réels et de laboratoire utilisent des fichiers publiés, avec licence et empreinte ; aucune valeur n'est lue sur une figure par un modèle.

Chaque cas et chaque fiche de modèle porte une ligne de vérification : par qui, avec quel modèle, quand et sur quoi. Dans `case.toml`, ce sont les champs `by`, `model`, `date` (AAAA-MM-JJ) et `scope` du bloc `[verification]`. Tout document de résultats dit en clair que la vérification a été faite par des agents, et par quels moyens.

Ce dispositif ne remplace pas le jugement d'un hydraulicien sur ce qui compte pour un métier. Si ce jugement arrive un jour d'un utilisateur réel, il entre sous forme de nouveaux cas.
