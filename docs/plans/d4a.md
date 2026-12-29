# D4a : modèle local non hydrostatique

| Élément | Valeur |
|---|---|
| Phase | D4a, modèle local non hydrostatique (modèle en couches) |
| État du plan | `esquisse` |
| Date | 29 décembre 2026 |
| Plafond | Ouvert, fixé quand le plan est affermi. Repère proposé par ce plan, sans valeur d'engagement : quatre semaines |
| Affermi | À l'entrée de la phase, par le pilote, relu par le contradicteur (section 11) |
| Sources | Dossier de conception, version 1.0 : plan de réalisation (ordre après le démonstrateur 1, vérification sans relecteur humain), analyse science et validation (couplage 2D et local, familles candidates, cas à mesures), analyse d'architecture (algèbre creuse, VTK, visualisation de la scène locale), règles du dépôt (profils, tests d'usage). Conventions : [conventions.md](conventions.md), résumées par le [guide](README.md). Numéros T, V, X, O : [decisions.md](decisions.md) |

> Esquisse : le but, le périmètre, les conditions d'entrée et les preuves de passage viennent de la conception. Les lots pressentis, leurs preuves, leur ordre, et les noms de bibliothèques ou de codes cités sont des pistes. Tout ce détail est ouvert : il est fixé à l'entrée de la phase, quand le plan est affermi (section 11).

## 1. But

Étudier un écoulement local où la pression n'est plus hydrostatique (déversoir à crête large, ressaut ondulé, courbure modérée) avec un modèle en couches qui prolonge le 2D. Ce modèle ajoute un système linéaire à chaque pas de temps : c'est une autre classe numérique que le 2D explicite, et c'est pourquoi la phase vient après l'alpha de [D6](d6.md). La preuve principale vient de mesures de laboratoire publiées et d'un code tiers exécuté, jamais lu par l'agent du moteur.

## 2. Périmètre et hors périmètre

Lignes de `docs/PRODUCT.md` concernées, toutes au statut `à l'étude` aujourd'hui :

| Ligne | Place dans D4a |
|---|---|
| F-LOC-001 | Le modèle en couches lui-même, sur les quatre surfaces, avec sa fiche et ses limites |
| F-LOC-002 | La scène 3D sommaire d'une étude locale sans géoréférencement : surface libre, coupes, sondes |
| F-LOC-003 | L'alimentation d'une étude locale par les résultats d'un calcul 2D, dans un seul sens |

| Hors de D4a | Pourquoi |
|---|---|
| F-LOC-004, calcul 3D complet d'un cas borné | Phase [D4b](d4b.md), essai de recherche borné |
| F-LOC-005, CFD 3D généraliste | Ligne `écarté` |
| F-1D-004, couplage dans les deux sens | Ligne `écarté` ; l'alimentation par le 2D reste à sens unique |
| F-2D-005, lois d'ouvrage dans le 2D | Ligne `à l'étude`, phase `non placée` : le modèle local n'est pas une loi d'ouvrage du 2D |
| Jets d'évacuateur, nappes décollées, vortex de prise d'eau | Hors du domaine d'un modèle à surface libre univaluée ; ils relèvent de [D4b](d4b.md) |

## 3. Conditions d'entrée

1. La porte de [D6](d6.md) est passée : l'alpha de ce qui est prouvé est livrée avant d'ouvrir une nouvelle classe numérique.
2. Le pilote a fait passer F-LOC-001, F-LOC-002 et F-LOC-003 à `prévu` à la porte de D6, parce qu'elles sont inscrites au périmètre de ce plan (V11).
3. Le corpus et les seuils sont figés avant le premier code du moteur (lot D4a-3).
4. Le choix de la famille (moyennée sur la verticale ou multicouche) et celui de la bibliothèque d'algèbre creuse sont tranchés par essai borné, chacun écrit en décision d'architecture (lots D4a-1 et D4a-2).
5. Ce plan est affermi (section 11).

## 4. Lots pressentis

| Lot | Objet | Agent proposé | Preuve pressentie | Sert |
|---|---|---|---|---|
| D4a-1 | Essai borné de deux jours entre les deux familles (non hydrostatique moyenné sur la verticale, multicouche non hydrostatique), à partir de la note « trajectoire 3D » de [R0](r0.md), `docs/science/local-models.md` ; fiche du modèle retenu (équations, conditions aux limites de pression, sec et mouillé, domaine de validité) | Science (Fable) ; le contradicteur écrit le programme de résidu d'après les articles | Décision d'architecture courte relue par le contradicteur ; résidu de la fiche contrôlé par calcul, avec témoin négatif | technique |
| D4a-2 | Essai borné de deux jours sur la bibliothèque d'algèbre creuse, sur un système de pression réel du modèle retenu : candidats en Rust pur, puisque le moteur n'a aucune dépendance native ; frontière de la nouvelle crate du modèle local | Architecture (Fable pour le choix, Opus pour la réalisation) | Décision d'architecture : temps de résolution, résidu atteint, résultats identiques quel que soit le nombre de fils ; contrôle des frontières vert | technique |
| D4a-3 | Corpus et seuils : ressauts sur obstacle et déversoirs (deux jeux publics de mesures de laboratoire, à inscrire au manifeste), autres jeux publiés que la famille retenue appelle, fichiers sous licence ouverte avec empreinte au manifeste ; cas non négociables du modèle en couches ; code tiers ouvert qualifié d'abord sur un cas publié par ses auteurs | Vérification (Fable pour la conception, Opus pour la rédaction) ; Exécution (Sonnet) pour le code tiers ; seuils challengés par le contradicteur | Le commit des cas au statut `ready` précède le premier commit du moteur ; le code tiers reproduit le cas de ses auteurs ; chaque témoin négatif échoue | F-LOC-001 |
| D4a-4 | Solveur en couches, écrit d'après les articles, sur le même maillage horizontal et le même traitement sec et mouillé que le 2D | Développement (Opus) ; accord du contradicteur sur chaque fusion | Cas non négociables réussis ; profil `standard` du 2D inchangé | F-LOC-001 |
| D4a-5 | Alimentation d'une étude locale par un calcul 2D, dans un seul sens, avec bilan du transfert ; la reconstruction d'un profil vertical à partir de valeurs moyennées n'est pas unique, son effet est mesuré | Développement (Opus) ; Science (Fable) pour le choix de la reconstruction | Bilan du transfert fermé ; effet de la reconstruction chiffré dans le rapport | F-LOC-003 |
| D4a-6 | Scène locale et surfaces : essai borné de deux jours entre le moteur de rendu retenu en R0 (O3) et VTK.js ; maquettes et missions d'usage écrites avant l'écran ; fichier d'étude, CLI, API et MCP du modèle local | Architecture (Fable) pour l'essai ; Produit et interface (Opus) ; Développement (Opus) | Décision d'architecture de la scène ; mêmes empreintes entre CLI, API et MCP ; rapport du profil `usage` | F-LOC-001, F-LOC-002, F-LOC-003 |
| D4a-7 | Validations locales : cas à mesures et comparaison au code tiers exécuté, limites du modèle écrites | Exécution (Sonnet) ; Science (Fable) pour les limites | Rapport du profil `etendu`, résultat de chaque cas conservé, réussi ou non | F-LOC-001 |

## 5. Vérifications exigées

| Profil | Rôle dans D4a |
|---|---|
| `smoke`, dans la CI | Les cas non négociables courts du modèle en couches y entrent ; le 2D y reste vert |
| `rapide` | Avant de pousser tout changement du modèle local ou de son solveur linéaire |
| `standard` | Une fois par jour quand le moteur a changé : le 2D et le 1D ne bougent pas |
| `logiciel` | CLI contre API contre MCP sur une étude locale, scène dans un navigateur |
| `usage` | Exigé : D4a livre un écran (scène locale, coupes, sondes). Missions et seuils écrits avant le code de l'écran, selon `docs/testing.md` |
| `etendu` | Avant la porte : bancs de laboratoire et code tiers |

## 6. Preuves de passage de la porte

1. Le corpus et les seuils ont été figés avant le premier code du moteur : l'historique git le montre.
2. Les mesures de laboratoire publiées ont été confrontées au modèle, à partir de fichiers sous licence ouverte avec empreinte ; aucune valeur n'est lue sur une figure. Le résultat de chaque cas pré-enregistré est conservé, réussi ou non, et expliqué dans les limites.
3. Le code tiers, qualifié sur un cas de ses auteurs, a été exécuté sur les mêmes cas. L'agent du moteur ne l'a pas lu.
4. Les cas non négociables du modèle en couches passent, rejoués depuis un clone propre.
5. Les quatre conditions de [conventions.md](conventions.md), section 3, et la lecture du `README.md` par trois lecteurs sans contexte.

## 7. Documentation livrée

La fiche du modèle en couches dans `docs/science/models/`, ses limites dans `docs/science/limits.md`, la matrice `docs/science/validation.md` régénérée, les jeux de laboratoire dans `docs/data/sources.md`, les décisions (famille, algèbre creuse, scène) dans `docs/architecture/adr/`, le schéma d'étude locale dans `docs/contracts/`, les maquettes dans `docs/design/` et un guide de l'étude locale dans `docs/guides/`.

## 8. Valeurs par défaut utilisées

T2 (pas de relecteur scientifique humain) ; V2 (plafond), V3 (aucune dépense), V4 (second fournisseur), V5 (machine de référence), V9 (porte de validation des fusions), V11 (passage à `prévu`), V13 (ordre après le démonstrateur 1) ; O3 pour l'essai de la scène ; X1, X5 et X12 pour leur colonne « en attendant ».

## 9. Risques propres à la phase

Risque d'ensemble : modéré à élevé.

| Risque | Parade |
|---|---|
| Le solveur linéaire à chaque pas casse le déterminisme selon le nombre de fils | Critère de l'essai D4a-2 ; test d'identité des résultats, comme pour le 2D |
| L'écosystème Rust de l'algèbre creuse est jeune (bibliothèques en 0.x) | Choix fait sur un système réel, par essai borné ; à l'échéance, le choix le plus simple est retenu |
| Le coût dépasse ce que la CI tolère | Cas courts seulement dans `smoke` ; les bancs vont dans `etendu` |
| Un code tiers candidat est sous licence copyleft | Ils sont exécutés en image figée, jamais lus ni liés, et aucun de leurs fichiers n'entre dans le dépôt (X1) |
| Les jeux de mesures sont lourds à télécharger | Corpus hors git, manifeste avec adresse, licence et empreinte ; la CI ne télécharge rien |
| La reconstruction du profil vertical en entrée fausse l'étude locale | Effet mesuré et écrit dans les limites (lot D4a-5) |
| L'écosystème VTK en Rust est faible | Si un format d'échange 3D est nécessaire, écriture VTK XML maison, décidée par l'agent d'architecture |

## 10. Ce qui ferait changer l'ordre

| Événement | Effet |
|---|---|
| Un avis du porteur du projet, ou le retour d'un utilisateur réel, confirme le besoin « ouvrages » | D4a passe avant [D5](d5.md) |
| La carte graphique de la machine de référence n'est pas utilisable par les agents | [D5](d5.md) passe après D4a |
| D4a se clôt en mode dégradé | Les lignes non prouvées restent `à l'étude` ; [D4b](d4b.md) garde sa condition d'entrée |

## 11. Affermissement du plan

À l'entrée de la phase, le pilote transforme cette esquisse en plan `prêt` : lots au grain de [conventions.md](conventions.md), section 5.2, plafond de la phase, liste des jeux de laboratoire, code tiers retenu parmi les codes ouverts du domaine (SWASH, NHWAVE, Basilisk), nom de la crate du modèle local, répartition des cas entre `smoke`, `standard` et `etendu`. Les trois choix tranchés par essai (famille, algèbre creuse, scène) sont inscrits dans [decisions.md](decisions.md) comme points ouverts renvoyant à leur décision d'architecture. Le contradicteur relit le plan affermi avant le premier lot. Le pilote réexamine aussi le tableau de la section 10 et écrit sa conclusion en tête du plan.

## 12. Nettoyage de fin de phase

`scripts/clean.sh phase` : en plus du nettoyage commun, les prototypes des trois essais d'entrée, les conteneurs du code tiers et ses images qui ne servent plus de référence, les champs volumineux qui ne sont pas des preuves. Le corpus de mesures reste dans le cache décrit par son manifeste. Le compte rendu est collé dans la section « Clôture ».

## 13. Clôture

À remplir par le pilote quand la porte passe (voir [conventions.md](conventions.md), section 5.6).
