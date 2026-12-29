# Plans d'implémentation : feuille de route détaillée et conventions

> État au 29 décembre 2026. Ce fichier porte le détail de la feuille de route et des conventions communes à tous les plans. **Il fait foi pour les règles.** Le [guide d'implémentation](README.md) en donne les grandes lignes et sert de point d'entrée ; ses sections 3 à 9 portent les mêmes numéros qu'ici. En cas d'écart entre les deux, c'est ce fichier qui a raison, et le guide est corrigé. Dès qu'il existe, `docs/testing.md` fait foi pour les profils de vérification et les tests d'usage.
> Les plans disent quoi faire, dans quel ordre et quoi prouver. Ils n'imposent ni qui le fait ni comment les agents sont lancés : c'est le choix du porteur du projet, à chaque lancement ([lancement.md](lancement.md)). L'avancement se lit dans [etat.md](etat.md).
> Ce dossier dit dans quel ordre et par quels lots le projet se réalise. Il ne décrit pas le produit : la référence du produit est `docs/PRODUCT.md`.
> Source : le dossier de conception du projet (plan de réalisation, règles du dépôt et décisions, version 1.0 du 29 décembre 2026). Ce dossier de conception reste hors du dépôt. Les plans en reprennent tout ce dont un agent a besoin : un clone du dépôt suffit pour exécuter un plan, sauf les exceptions de la section 9.
> Préséance en cas de contradiction : `docs/PRODUCT.md`, puis les décisions d'architecture (`docs/architecture/adr/`), puis le plan de la phase. Le document le plus bas est corrigé.

## 1. Contenu du dossier

| Fichier | Rôle |
|---|---|
| [README.md](README.md) | Le guide d'implémentation : le déroulé phase par phase et les règles communes, en grandes lignes |
| `conventions.md` | Ce fichier : ordre des phases, portes, état des plans, conventions communes, dans leur détail |
| [lancement.md](lancement.md) | Comment lancer et reprendre les agents, les cas d'arrêt, ce qui remonte au porteur |
| [etat.md](etat.md) | L'avancement, une ligne par lot des phases ouvertes |
| [decisions.md](decisions.md) | Décisions prises (T), valeurs par défaut (V), décisions réservées au porteur du projet (X), points tranchés par essai (O). Les plans y renvoient par numéro |
| [archive/s0.md](archive/s0.md) | Socle du dépôt, plan clos |
| [r0.md](r0.md), [r0-essais.md](r0-essais.md), [r0-produit.md](r0-produit.md) | Consolidation : science, validation, données et synthèse ; essais techniques ; produit et maquettes |
| [d0.md](d0.md) | Fondations |
| [d1.md](d1.md) | Solveur 2D |
| [d2.md](d2.md) | Studio et première étude (démonstrateur 1) |
| [c1.md](c1.md) | Campagnes |
| [d3.md](d3.md) | Modèle 1D et emboîtement |
| [d5.md](d5.md) | Passage à l'échelle |
| [d6.md](d6.md) | Version alpha intégrée |
| [d4a.md](d4a.md) | Modèle local non hydrostatique |
| [d4b.md](d4b.md) | CFD 3D, essai de recherche borné |
| `archive/` | Plans clos, avec leur section « Clôture » remplie. Le dossier est créé à la première clôture |

## 2. Ordre des phases et dépendances

```text
S0  Socle du dépôt            fichiers de tête, docs/PRODUCT.md, contrôles, script de nettoyage
        |
R0  Consolidation             vague 1 : fil vertical jetable, science, accès aux données,
    (deux vagues)                       essais d'outillage, premières maquettes
                              vague 2 : corpus et seuils, essai de visualisation, sites, maquettes
                              puis R-SYN : dossier de décision
        |  == porte R0 ==
        |
D0  Fondations                contrats, dossier de calcul, CLI, API, MCP local, cas factice
D1  Solveur 2D                noyau prouvé, échelle de vérification, mesures
D2  Studio et première étude  import du terrain, interface, comparaison de variantes
        |  == démonstrateur 1 : parcours complet, testé par des agents ==
C1  Campagnes                 lots de calculs, Slurm local (dès D1 close, en parallèle de D2)
        |
    Ordre par défaut de la suite (décision V13) :
D5  passage à l'échelle  ->  D3  1D et emboîtement  ->  D6  alpha intégrée
D4a modèle non hydrostatique (après D6)      D4b CFD 3D : essai de recherche borné (après D4a)
```

| Rang | Phase | Plan | Condition d'entrée | Plafond |
|---|---|---|---|---|
| 1 | S0, socle du dépôt | [s0.md](archive/s0.md) | Lancement par le porteur du projet | Une journée (V2) |
| 2 | R0, consolidation | [r0.md](r0.md) | S0 close | Deux vagues d'une semaine, puis trois jours de synthèse et de porte (V2) |
| 3 | D0, fondations | [d0.md](d0.md) | Porte R0 passée (V12) | Ouvert, fixé à la porte R0 (O10). Repère proposé : deux semaines |
| 4 | D1, solveur 2D | [d1.md](d1.md) | D0 close ; corpus et seuils figés | Ouvert, fixé à la porte R0 (O10). Repère proposé : trois semaines |
| 5 | D2, studio et première étude | [d2.md](d2.md) | D1 close ; maquettes et missions d'usage passées en revue | Ouvert, fixé à la porte R0 (O10). Repère proposé : quatre semaines |
| 5 bis | C1, campagnes | [c1.md](c1.md) | D1 close ; avance en parallèle de D2 | Ouvert, fixé à l'entrée de la phase. Repère proposé : une semaine |
| 6 | D5, passage à l'échelle | [d5.md](d5.md) | D2 close ; cible CAP-1 non atteinte sur processeur, sinon la phase se réduit à son lot de mesures | Ouvert, fixé à l'entrée de la phase. Repère proposé : deux semaines |
| 7 | D3, 1D et emboîtement | [d3.md](d3.md) | D5 close ; cas du 1D et du couplage figés | Ouvert, fixé à l'entrée de la phase. Repère proposé : trois semaines |
| 8 | D6, alpha intégrée | [d6.md](d6.md) | D3 et D5 closes | Ouvert, fixé à l'entrée de la phase. Repère proposé : trois semaines |
| 9 | D4a, modèle non hydrostatique | [d4a.md](d4a.md) | D6 close ; corpus et seuils figés avant le premier code | Ouvert, fixé à l'entrée de la phase. Repère proposé : quatre semaines |
| 10 | D4b, CFD 3D | [d4b.md](d4b.md) | D4a close | Ouvert, fixé à l'entrée de la phase. Repère proposé : deux semaines, essai borné |

Les durées sont des plafonds, pas des mesures : une phase se clôt dès que ses preuves sont réunies. Seuls les plafonds de S0, de R0 et des essais viennent de la conception. Les autres sont des repères proposés par ces plans, sans valeur d'engagement : ceux de D0 à D2 sont fixés à la porte R0 d'après le débit mesuré (O10), ceux des esquisses quand le plan est affermi. Chaque essai technique a deux jours : à l'échéance, le choix le plus simple est retenu et la question est rouverte plus tard.

Aucune phase après D2 ne démarre avant que D1 ait passé ses preuves. D4b ne dépasse pas son essai sans demande du porteur.

## 3. Les portes

Aucune porte n'attend une personne. Une porte passe quand quatre conditions sont réunies :

1. Les preuves de passage existent, et ce sont des artefacts produits par des programmes (rapport de validation, journal de CI, rapport d'usage).
2. Les profils exigés ont été rejoués depuis un clone propre, sur la machine de référence (V5). Le clone propre de porte se fait sous la racine temporaire du projet (`.work/gate-clone/`), pour porter l'étiquette et partir au nettoyage.
3. Le contradicteur, un autre modèle que l'auteur et d'un autre fournisseur quand c'est possible, a relu les preuves et n'a plus d'objection bloquante écrite. Sans second fournisseur, la condition se remplit par le repli de la section 5.4, avec sa mention.
4. Le nettoyage de fin de phase est fait, et son compte rendu est joint.

| Si la porte ne passe pas | Suite |
|---|---|
| Une preuve manque à l'échéance, hors cas non négociable | Clôture dégradée : la capacité reste `à l'étude` ou sort du lot, et l'écart est écrit dans la clôture |
| Le contradicteur maintient une objection bloquante | Deux tours de correction au plus, puis clôture dégradée sur le point contesté |
| Un cas non négociable échoue (invariant exact, ordre de convergence ; dans les tests d'usage, parcours de référence ou lecture d'un résultat) | La phase ne passe pas. Une boîte de correction, renouvelée une fois. Ensuite, tout ce qui en dépend s'arrête et le pilote le signale au porteur. Aucun seuil n'est déplacé pour repartir |

C'est le seul arrêt prévu : la chaîne s'arrête d'elle-même plutôt que d'avancer sur une physique fausse.

À partir de la porte R0, chaque porte comprend aussi la lecture du `README.md` de la racine par trois lecteurs sans contexte, de même que chaque PR qui le modifie à partir de la fin du lot R-D2 (protocole dans `docs/testing.md`).

## 4. État des plans

| État | Sens |
|---|---|
| `prêt` | Détaillé, exécutable dès que ses conditions d'entrée sont remplies |
| `prêt, à affermir à la porte R0` | Détaillé, avec des paramètres ouverts nommés. Les lots sont écrits sur les valeurs par défaut de la conception. L'agent de synthèse de R0 donne leur valeur aux paramètres, reprend les lots que ces valeurs changent, et donne une charge à chaque lot |
| `esquisse` | Phase lointaine : but, périmètre, conditions d'entrée, preuves de passage, lots pressentis, risques. Tout son détail est ouvert. Le pilote l'affermit à l'entrée de la phase, le contradicteur relit |
| `actif` | Phase en cours |
| `clos` | Section « Clôture » remplie ; le plan est dans `archive/` |

| Plan | État au 29 décembre 2026 | Affermi quand, par qui |
|---|---|---|
| S0 | `clos` le 29 décembre 2026 | Sans objet |
| R0 | `actif` depuis le 29 décembre 2026 | Sans objet |
| D0, D1, D2 | `prêt, à affermir à la porte R0` | À la porte R0, par l'agent de synthèse (lot R-SYN de [r0.md](r0.md)). D0 ne reçoit que les valeurs issues des essais et la charge de ses lots |
| C1, D3, D5, D6, D4a, D4b | `esquisse` | À l'entrée de la phase, par le pilote, relu par le contradicteur |

Le pilote tient ce tableau à jour dans la PR qui change l'état d'un plan.

Règle d'écriture de ce qui est ouvert : la phase d'étude (R0) reste à faire. Une valeur par défaut de la conception se cite comme valeur par défaut. Ce qui n'a pas de valeur par défaut s'écrit « ouvert », avec l'endroit et le moment où ce sera fixé. Rien de ce qui dépend de l'étude n'est présenté comme acquis.

## 5. Conventions communes à tous les plans

### 5.1. Structure d'un plan

Chaque plan contient, dans cet ordre : un en-tête (phase, état, date, sources), le but, le périmètre et le hors périmètre, les conditions d'entrée, les paramètres ouverts s'il y en a, les lots, les vérifications exigées, les preuves de passage de la porte, la documentation livrée, les valeurs par défaut utilisées, les risques propres à la phase, le nettoyage de fin de phase, et une section « Clôture » vide que le pilote remplit.

Un plan ne recopie ni `docs/PRODUCT.md` ni une fiche de modèle : il y renvoie par identifiant ou par chemin. Les seuls fichiers du dépôt nommés d'après une phase sont les plans de ce dossier.

### 5.2. Structure d'un lot

Un lot est la plus petite unité de travail confiée à un agent. Il porte un identifiant (`S0-2`, `R-A1`, `E3`, `D1-4`) et les champs suivants.

| Champ | Contenu |
|---|---|
| Objectif | Ce que le lot change, en une ou deux phrases |
| Agent proposé | Le rôle et le modèle proposés par défaut pour l'auteur, puis pour la vérification. C'est une proposition : le porteur décide des agents qu'il lance (section 5.4) |
| Dépend de | Les lots qui doivent être fusionnés avant |
| Fichiers | Les chemins créés ou modifiés |
| Sert | Les identifiants de `docs/PRODUCT.md` servis, ou le mot « technique » |
| Preuve | Un artefact produit par un programme, avec la commande ou le contrôle qui le produit |
| Nettoyage | Ce que le lot supprime en finissant, en plus du nettoyage commun |
| Étapes | La liste numérotée de ce qui s'enchaîne |

Règles d'exécution d'un lot :

1. Un lot, une branche (`lot/<identifiant>`), un espace de travail git, une PR. `scripts/ci.sh` passe en local avant le push. La PR est ouverte en brouillon dès la première étape, avec les étapes du lot en cases à cocher : elle réserve le lot, et l'état du lot s'y lit. Un commit est poussé à chaque étape terminée, pour qu'une autre session puisse reprendre le lot depuis sa branche.
2. La description de la PR porte : l'identifiant de la fonctionnalité servie ou le mot « technique » ; les valeurs par défaut appliquées ; la preuve du lot (commande et résultat) ; le compte rendu de nettoyage.
3. La fusion est automatique quand la CI passe : personne ne l'approuve. L'agent qui tient le lot attend la fin de la CI, remet la branche sur `main`, vérifie que `scripts/ci.sh` repasse, puis fusionne si la ligne d'accord exigée est présente (par exemple `gh pr checks <n> --watch`, puis `gh pr merge <n> --squash --delete-branch`). Aucune protection de branche n'est requise. Sur le moteur et sur `validation/` (cas, références, missions, seuils), il faut en plus l'accord écrit du contradicteur : une ligne de la PR (rôle, modèle, commit relu). Les rapports de mesures sous `validation/reports/` n'exigent pas cet accord. Avec une seule identité GitHub, c'est une discipline tracée, pas un verrou (V6).
4. Le statut d'une ligne de `docs/PRODUCT.md` change dans la PR qui livre : `en cours` à l'ouverture du premier lot qui la sert, `livré` avec sa preuve. La PR d'un lot met aussi à jour sa ligne dans [etat.md](etat.md).
5. Un lot se termine par son nettoyage (section 6). Un lot abandonné est fermé par une PR close qui dit pourquoi.
6. Un lot dont la preuve ne peut pas échouer n'est pas fini : chaque contrôle nouveau est d'abord essayé sur une entrée volontairement fausse, et doit échouer (témoin négatif).

### 5.3. Preuves

- Une preuve est un artefact rejouable, jamais la déclaration d'un agent.
- Les profils de vérification (`smoke`, `rapide`, `standard`, `logiciel`, `usage`, `etendu`, `campagne`), leurs durées cibles et leurs règles sont décrits dans `docs/testing.md`, écrit en S0.
- Le dernier rapport de chaque profil vit à un chemin fixe sous `validation/reports/` et est écrasé à chaque rejeu. Les preuves d'une porte de phase sont conservées à part, sous `validation/reports/gates/<phase>/`, et ne sont jamais réécrites.
- Tout chiffre cité dans un document renvoie au rapport qui le porte.
- Un échec significatif se conserve. Un seuil ne se déplace pas pour faire passer un cas, et ne change jamais dans la PR qui fait passer ce cas.

### 5.4. Rôles et modèles : une répartition proposée

Le tableau ci-dessous, et le champ « Agent proposé » de chaque lot, donnent une répartition par défaut. Ce n'est pas une règle : le porteur du projet décide des agents qu'il lance, à chaque lancement. Le nombre d'agents, le modèle de chaque rôle, une session par phase ou par lot, le parallélisme, l'outil d'orchestration et l'enchaînement des phases sont ses choix. Les rôles décrivent des responsabilités à tenir, pas des sessions à ouvrir : un même agent peut en tenir plusieurs, dans la limite des quatre exigences écrites plus bas.

| Rôle | Mission | Modèle proposé par défaut |
|---|---|---|
| Pilote | Tient les plans, applique les valeurs par défaut, tient les portes, écrit les clôtures | Fable |
| Science | Fiches de modèle, schémas, dérivations | Fable |
| Vérification | Références, seuils, cas, écrits avant et sans le moteur | Fable pour la conception, Opus pour la rédaction |
| Contradicteur | Cherche les contre-exemples avant chaque porte ; écrit l'oracle et le programme de résidu ; donne son accord sur les fusions du moteur et de `validation/` | Effort élevé ; un autre modèle que l'auteur de ce qu'il relit, d'un autre fournisseur quand c'est possible (V4) |
| Architecture | Contrats, frontières, décisions, essais techniques | Fable pour les choix, Opus pour la réalisation |
| Développement | Implémente les lots autorisés, remanie le code | Opus |
| Exécution | Lance les tests et les validations, rejoue les portes, trie les échecs et les constats d'usage, fait le nettoyage | Sonnet |
| Produit et interface | `docs/PRODUCT.md`, parcours, missions d'usage, maquettes | Opus |
| Testeurs d'usage et lecteurs naïfs | Pilotent l'application ou lisent le `README.md` sans rien connaître du projet | Sonnet, un modèle d'un autre fournisseur et un petit modèle ; session neuve à chaque passe |

Quatre exigences ne se relâchent pas, quel que soit le choix des agents, parce que la preuve en dépend :

1. Celui qui implémente ne fixe ni les références, ni les seuils, ni les missions d'usage.
2. L'agent du moteur travaille d'après les articles. Il ne lit aucun code tiers : les codes tiers sont exécutés, jamais lus par lui ni copiés.
3. La relecture contradictoire vient d'un autre modèle que l'auteur, et d'un autre fournisseur quand c'est possible. Le programme de résidu et l'oracle sont écrits ainsi, d'après l'article, pas d'après la fiche de modèle.
4. Une preuve est un artefact produit par un programme, jamais la déclaration d'un agent. Dans le même esprit, un testeur d'usage ou un lecteur naïf travaille en session isolée : il ne lit ni le code, ni les maquettes, ni `docs/PRODUCT.md`.

Repli quand le second fournisseur manque, ou s'il est saturé après deux nouvelles tentatives espacées d'une heure : essayer l'autre fournisseur (Codex ou Gemini) ; sinon, la relecture est faite par un modèle différent de celui de l'auteur (par défaut Opus pour un auteur Fable, Fable pour un auteur Opus). La ligne d'accord porte alors la mention « second fournisseur : non disponible », le pilote le signale au porteur, et la clôture liste ces relectures, à refaire dès qu'un second fournisseur répond. Le travail continue, et la condition 3 d'une porte est remplie avec cette mention.

### 5.5. Règle des valeurs par défaut

Aucune étape n'attend une personne. Dans le doute, un agent applique la valeur par défaut écrite dans [decisions.md](decisions.md) et note son choix dans la PR. Chaque plan liste les valeurs par défaut qu'il utilise.

- Un point ouvert (O) est tranché par un agent, sur essai ou sur mesure, par une décision d'architecture courte (30 lignes au plus) que relit le contradicteur.
- Une décision réservée au porteur (X) n'est jamais prise par un agent, et ne bloque rien : la colonne « en attendant » de [decisions.md](decisions.md) dit avec quoi on avance.
- Un agent ne crée aucun compte, n'engage aucune dépense et ne publie rien hors du dépôt.

### 5.6. Clôture et archivage

Quand la porte passe, le pilote :

1. Remplit la section « Clôture » du plan : preuves (chemins des rapports), échecs conservés, changements de seuils, fusions protégées, exceptions à la limite de longueur, valeurs par défaut utilisées, idées laissées `à l'étude`, compte rendu du nettoyage de phase, questions pour le porteur.
2. Met à jour `docs/PRODUCT.md` : statuts livrés, et passage à `prévu` des seules capacités inscrites au périmètre de la phase suivante dans son plan (V11).
3. Déplace le plan dans `archive/`, et corrige dans la même PR les renvois vers ce plan (ce dossier, `docs/PRODUCT.md`, index de `docs/`).
4. Met à jour, dans la même PR, le tableau de la section 4, celui de la section 1 du guide et [etat.md](etat.md). Affermit le plan suivant si c'est une esquisse, puis le passe à l'état `actif` si ses conditions d'entrée sont remplies, en écrivant la date de début dans son en-tête : les échéances se comptent en jours calendaires depuis cette date.
5. Signale la clôture au porteur, dans la session qui a lancé l'exécution. La section « Clôture » tient lieu de compte rendu de phase. Aucune réponse n'est attendue.

Une clôture dégradée suit les mêmes étapes et écrit en tête ce qui manque.

## 6. Nettoyage

L'espace de travail est tenu propre par un seul point d'entrée, `scripts/clean.sh <portée>`, livré en S0. Sans option il liste ce qu'il supprimerait. Avec `--apply` il supprime ce qu'il vient de lister, puis affiche son compte rendu.

| Quand | Portée | Ce qui est traité |
|---|---|---|
| À la fin de chaque lot, après la fusion de sa PR ou son abandon écrit | `lot` | L'espace de travail git et la branche du lot (locale et distante), ses conteneurs, ses processus, ses fichiers temporaires |
| À la fin de chaque phase, avant la porte | `phase` | Tout ce que traite `lot`, plus : images, volumes, réseaux et cache de construction Docker du projet ; prototypes jetables de la phase ; caches de compilation des espaces supprimés et produits de compilation vieux de plus de quatorze jours ; traces d'usage et rapports non conservés ; plan clos déplacé en archive ; caches et artefacts GitHub du dépôt ; branches distantes fusionnées |
| Chaque semaine d'activité | `phase`, en listage | Le listage est lancé, ce qui est sûr est appliqué et le reste est signalé. C'est ce qui attrape les restes d'un lot interrompu. Le faire à chaque début de session de pilotage le rend indépendant de toute horloge |

Ce qui rend le nettoyage sûr :

- Tout ce qu'un agent crée hors de git (conteneur, image, volume, réseau, fichier temporaire, processus) porte l'étiquette du projet, fixée en S0.
- Le script ne connaît que les espaces de travail de ce dépôt, cette étiquette, la racine temporaire du projet et ce dépôt GitHub. Il n'emploie aucune commande de purge globale et ne touche à rien qui appartienne à un autre projet de la machine.
- Un espace de travail qui contient des modifications non enregistrées ou des commits non poussés n'est pas supprimé : il est signalé.
- Une preuve n'est jamais supprimée : rapports conservés, références, cas, missions, traces des portes.

Preuve du nettoyage : le compte rendu du script (supprimé, signalé et pourquoi, espace rendu), collé dans la PR du lot ou dans la section « Clôture » du plan. Il n'y a pas de fichier de compte rendu daté. Une porte exige un listage vide, ou des restes justifiés un par un.

## 7. La place du porteur du projet

- Il lance l'exécution des plans : les agents ne se lancent pas seuls. Ensuite, rien ne l'attend. Il décide des agents qu'il lance et de la façon de les lancer (section 5.4) ; [lancement.md](lancement.md) propose une façon de faire et dit comment reprendre.
- Avant de lancer, il règle lui-même les autorisations des sessions pour les commandes dont les plans ont besoin : c'est le seul réglage qui lui revient. Un agent ne modifie jamais ces autorisations ; s'il rencontre une demande d'autorisation, il la signale et continue sur un autre lot.
- Il est informé : une clôture à chaque fin de phase, un signalement en cas d'arrêt ou d'indisponibilité du second fournisseur.
- Il peut intervenir à tout moment : changer une valeur par défaut, l'ordre des phases, une ligne de `docs/PRODUCT.md`, une maquette. Son avis prend effet au lot suivant. Ce qui est déjà fusionné est repris par un nouveau lot, pas défait.
- Lui seul prend les décisions qui engagent la société vers l'extérieur (liste X de [decisions.md](decisions.md)). Aucune ne bloque une phase.

## 8. Ce qui ferait changer l'ordre après le démonstrateur 1

Trois règles fixent l'ordre par défaut : étendre d'abord là où le moteur déjà prouvé sert d'oracle ; livrer une alpha de ce qui est prouvé avant d'ouvrir une nouvelle classe numérique ; tenir la recherche hors du chemin critique.

| Événement | Effet |
|---|---|
| Un avis du porteur, ou le retour d'un utilisateur réel s'il en sollicite un | L'ordre change à la phase suivante. Par exemple, D4a passe avant D5 si le besoin « ouvrages » se confirme |
| D2 et C1 montrent que le démonstrateur se calcule dans le temps visé | D5 réduite à son lot de mesures, D6 avancée |
| D2 montre que la grille uniforme rend le démonstrateur infaisable | Un essai « maillage » (blocs emboîtés ou non structuré) passe avant D3 |
| Le critère de bénéfice de D3 échoue | Échec conservé ; le 1D reste `à l'étude`, la suite continue |
| La carte graphique de la machine de référence n'est pas utilisable par les agents | D5 passe après D4a ; ce report écrit tient lieu de condition sur D5 pour l'entrée de D6 |

Le pilote réexamine ce tableau à chaque entrée de phase et écrit sa conclusion en tête du plan qu'il affermit.

## 9. Ce qui reste hors du dépôt

Le dossier de conception contient de la prospection : il reste sur la machine de référence, hors du dépôt (V7). Son emplacement est déclaré ici, une fois : c'est le dossier `conception/` voisin du clone principal, soit `../conception/` depuis la racine de ce clone. Depuis un espace de travail git, ce chemin se calcule à partir du dossier git commun, jamais à partir du répertoire courant. Aucun chemin absolu de la machine n'entre dans le dépôt. Les prototypes jetables y vivent sous `essais/<sujet>/` et les missions d'usage de réserve sous `usage-reserve/`. Quand un plan écrit `conception/essais/`, c'est de ce dossier qu'il parle.

Trois moments en dépendent, et ils s'exécutent donc sur cette machine.

| Moment | Ce qui est lu ou écrit hors du dépôt |
|---|---|
| S0 | Copie de la référence du produit vers `docs/PRODUCT.md` et transcription des règles dans le dépôt |
| R0 | Prototypes jetables rangés dans `conception/essais/`, détruits au nettoyage de fin de phase |
| Portes des phases qui livrent un écran (D2, puis D3, D6 et D4a) | Missions d'usage de réserve, tenues hors du dépôt jusqu'à la porte pour que l'interface ne leur soit pas ajustée. Elles entrent dans le dépôt après la porte, et de nouvelles missions de réserve sont écrites pour la porte suivante |

Aucun nom de personne, de client ni de prospect n'entre dans le dépôt. Seules des données publiques sous licence ouverte y entrent ou sont fournies aux agents (X12).

Secrets de développement. Ils vivent dans un fichier `.env` rangé dans le dossier parent du clone principal, à côté du dossier de conception, hors de tout dépôt git. C'est là que se trouve le jeton d'accès à l'API de GitHub (variable `GH_TOKEN`), fourni par le porteur, et que viendront les autres secrets nécessaires au développement. Quatre règles, sans exception :

1. Un agent charge ce fichier dans son environnement au moment de s'en servir, et seulement à ce moment.
2. Il n'en affiche jamais le contenu, et ne le recopie jamais dans le dépôt, dans une PR, dans un message de commit, dans un journal ni dans un rapport.
3. Il ne s'en sert que pour ce dépôt : le jeton est personnel et ouvre d'autres dépôts, auxquels un agent ne touche pas.
4. Aucun fichier `.env` n'est suivi par git : le `.gitignore` de la racine l'exclut, et le contrôle du job `hygiene` échoue s'il en trouve un.

## 10. Performance : en tête, sans excès

| À mesurer tôt, sans seuil bloquant | À ne pas fermer par l'architecture | Prématuré avant un solveur validé |
|---|---|---|
| Cellules mises à jour par seconde et par cœur (dès le fil vertical de R0) | Tableaux plats par variable | Vectorisation à la main |
| Accélération de 1 à N fils | Aucune allocation dans la boucle en temps | GPU, calcul distribué |
| Mémoire par cellule, part des écritures | Un alias unique pour le type flottant | Maillage adaptatif ou non structuré |
| Temps d'ouverture et fluidité de l'interface | Champs transmis en binaire, jamais en JSON | Pyramides de tuiles de résultats |
| Durée de la CI et de la compilation | Exécution par sous-processus, donc remplaçable | Allocateurs spéciaux |

Les mesures vont dans un journal par commit, lu en tendance, sur la machine de référence. Un seul critère est bloquant dès D1 : la durée des contrôles physiques de la CI.

## 11. Lancer, suivre et reprendre

[lancement.md](lancement.md) est le point d'entrée pour mettre les agents au travail, et [etat.md](etat.md) celui de l'avancement. Ce que les conventions en fixent tient en trois points, qui valent quelle que soit la façon de lancer :

1. Tout l'état du travail est écrit dans le dépôt : les plans, [etat.md](etat.md), les PR, les preuves. Une session neuve peut reprendre sans la mémoire d'une autre.
2. L'état d'un lot se lit à deux endroits qui disent la même chose : sa ligne dans [etat.md](etat.md), mise à jour par la PR du lot, et sa PR elle-même (aucune branche ni PR : à faire ; PR en brouillon ou ouverte : en cours ; PR fusionnée : fait ; PR fermée avec sa raison : reporté, la raison disant s'il est abandonné).
3. Un lot dont la PR en brouillon n'avance plus est repris depuis sa branche, à partir des étapes cochées. Un lot fait n'est jamais refait.
