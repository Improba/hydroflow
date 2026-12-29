# D4b : CFD 3D, essai de recherche borné

| Élément | Valeur |
|---|---|
| Phase | D4b, CFD 3D : essai de recherche borné |
| État du plan | `esquisse` |
| Date | 29 décembre 2026 |
| Plafond | Ouvert, fixé quand le plan est affermi. Repère proposé par ce plan, sans valeur d'engagement : deux semaines, boîte de temps de l'essai |
| Affermi | À l'entrée de la phase, par le pilote, relu par le contradicteur (section 11) |
| Sources | Dossier de conception, version 1.0 : plan de réalisation (ordre après le démonstrateur 1, vérification sans relecteur humain), analyse science et validation (couplage 2D et 3D, familles 3D candidates, seuils fixés avant le moteur), analyse d'architecture (algèbre creuse, découpage du moteur), règles du dépôt (profils). Conventions : [conventions.md](conventions.md), résumées par le [guide](README.md). Numéros T, V, X, O : [decisions.md](decisions.md) |

> Esquisse : le but, le périmètre, les conditions d'entrée et les preuves de passage viennent de la conception. Les lots pressentis, leurs preuves, leur ordre, et les noms de bibliothèques ou de codes cités sont des pistes. Tout ce détail est ouvert : il est fixé à l'entrée de la phase, quand le plan est affermi (section 11).

## 1. But

Répondre à une seule question de recherche, sur un seul cas de laboratoire publié, avec des critères pré-enregistrés et dans une boîte de temps : un calcul 3D complet, écrit d'après les articles, rend-il une configuration bornée (jet, nappe décollée ou écoulement sous vanne) dans les critères fixés avant le premier code ? D4b est un essai, pas un développement. Elle n'est jamais sur le chemin critique. Son échec se conserve ; sa réussite ouvre seulement des lignes `à l'étude`. Chaque résultat porte un statut de recherche.

## 2. Périmètre et hors périmètre

Ligne de `docs/PRODUCT.md` concernée, au statut `à l'étude` aujourd'hui :

| Ligne | Place dans D4b |
|---|---|
| F-LOC-004 | Le calcul 3D complet du cas de l'essai, en CLI seule, avec un statut de recherche affiché sur chaque résultat |

| Hors de D4b | Pourquoi |
|---|---|
| F-LOC-005, CFD 3D généraliste | Ligne `écarté` : chantier d'une tout autre ampleur, qui absorberait le projet |
| Toute configuration autre que celle de l'essai | Une réussite ouvre au plus des lignes `à l'étude` ; un agent n'en fait passer aucune à `prévu` |
| Couplage avec le 2D ou avec le modèle en couches | Aucune ligne ne le porte ; F-1D-004 (deux sens) est `écarté` |
| Interface, scène 3D, API et MCP du calcul 3D | F-LOC-004 n'a que la surface CLI |
| Prolonger l'essai au-delà de sa boîte de temps | Seulement sur demande du porteur du projet |

## 3. Conditions d'entrée

1. La porte de [D4a](d4a.md) est passée.
2. Le pilote a fait passer F-LOC-004 à `prévu` à la porte de D4a, parce qu'elle est inscrite au périmètre de ce plan (V11). Ce statut couvre l'essai seul.
3. La question, le cas de laboratoire, les observables, les critères et la boîte de temps sont pré-enregistrés avant le premier code (lot D4b-1).
4. Ce plan est affermi (section 11).

## 4. Lots pressentis

| Lot | Objet | Agent proposé | Preuve pressentie | Sert |
|---|---|---|---|---|
| D4b-1 | Pré-enregistrement : la question, le cas de laboratoire publié (fichiers sous licence ouverte, empreinte au manifeste), les observables, les critères de réussite et d'échec, la boîte de temps, un témoin négatif par critère | Vérification (Fable pour la conception, Opus pour la rédaction) ; critères challengés par le contradicteur | Le commit du pré-enregistrement précède le premier commit de code de l'essai ; chaque témoin négatif échoue | F-LOC-004 |
| D4b-2 | Fiche de recherche et choix de la famille (volume de fluide eulérien avec projection, famille de référence pour ces configurations ; ou particules lissées, à instruire avec leurs limites : régimes permanents, conditions d'entrée et de sortie), modèle de turbulence, solveur de pression réutilisant la bibliothèque d'algèbre creuse de D4a, taille du cas tenable sur la machine de référence | Science (Fable) ; Architecture (Fable) pour la décision ; le contradicteur écrit le programme de résidu | Décision d'architecture courte relue par le contradicteur ; résidu contrôlé par calcul | technique |
| D4b-3 | Code tiers ouvert (OpenFOAM pour la famille à volume de fluide, DualSPHysics pour les particules) qualifié sur un cas publié par ses auteurs, puis exécuté sur le cas de l'essai, en image figée | Exécution (Sonnet) ; jamais lu par l'agent du moteur | Le cas des auteurs est reproduit ; sorties de référence avec empreinte | technique |
| D4b-4 | Code de l'essai, écrit d'après les articles, dans sa propre crate (`-solver3d` sur la trajectoire de `docs/architecture/overview.md`), jamais activé par défaut ; commande CLI ; statut de recherche inscrit au manifeste et sur chaque sortie | Développement (Opus) ; accord du contradicteur sur chaque fusion | Le cas de l'essai tourne de bout en bout par la CLI ; un test vérifie que le statut de recherche figure sur chaque sortie | F-LOC-004 |
| D4b-5 | Exécution de l'essai, comparaison aux mesures et au code tiers, verdict au regard des critères pré-enregistrés | Exécution (Sonnet) ; verdict par le pilote (Fable), relu par le contradicteur | Rapport de recherche conservé sous `validation/reports/gates/d4b/`, réussi ou non | F-LOC-004 |

## 5. Vérifications exigées

| Profil | Rôle dans D4b |
|---|---|
| `smoke`, dans la CI | Reste vert à chaque PR : l'essai ne change aucun autre modèle |
| `rapide` | Rejoué si un lot touche du code partagé, par exemple le solveur linéaire |
| `standard` | Rejoué avant la porte, comme pour toute porte : le 2D, le 1D et le modèle en couches ne bougent pas |
| `logiciel` | Test de bout en bout de la commande CLI et du statut de recherche |
| `etendu` | L'essai lui-même : cas de laboratoire, code tiers |

Le profil `usage` n'est pas exigé : D4b ne livre aucun écran.

## 6. Preuves de passage de la porte

1. Le pré-enregistrement précède le premier code : l'historique git le montre.
2. L'essai a été confronté aux mesures publiées du cas de laboratoire, à partir de fichiers avec licence et empreinte. Le verdict est écrit au regard des critères pré-enregistrés, sans qu'aucun critère ait bougé.
3. Le résultat est conservé, réussi ou non, avec son statut de recherche.
4. Les quatre conditions de [conventions.md](conventions.md), section 3, et la lecture du `README.md` par trois lecteurs sans contexte.

En cas d'échec, la porte passe quand même : l'échec conservé est le résultat de l'essai, et F-LOC-004 revient à `à l'étude` dans une clôture dégradée. En cas de réussite, F-LOC-004 passe à `livré` en CLI avec son statut de recherche, et toute suite n'ouvre que des lignes `à l'étude`.

## 7. Documentation livrée

Une fiche de recherche dans `docs/science/models/`, marquée comme telle ; le verdict et ses limites dans `docs/science/limits.md` ; le cas de laboratoire dans `docs/data/sources.md` ; la décision d'architecture de la famille dans `docs/architecture/adr/` ; l'usage de la commande dans `docs/guides/`, avec le statut de recherche écrit en clair.

## 8. Valeurs par défaut utilisées

T2 (pas de relecteur scientifique humain) ; V2 (boîte de temps), V3 (aucune dépense), V4 (second fournisseur), V5 (machine de référence), V11 (passage à `prévu`), V13 (D4b en essai de recherche borné) ; X1, X5 et X7 pour leur colonne « en attendant ».

## 9. Risques propres à la phase

Risque d'ensemble : très élevé.

| Risque | Parade |
|---|---|
| La CFD 3D absorbe le projet | Une question, une boîte de temps, jamais sur le chemin critique ; rien ne dépasse l'essai sans demande du porteur du projet |
| Le solveur de pression et le modèle de turbulence ne convergent pas dans la boîte | L'échec est un résultat : il se conserve et s'écrit dans les limites |
| Le cas dépasse la machine de référence (ordre de grandeur estimé : de 10^6 à 10^8 mailles) | Taille fixée à l'entrée d'après la machine ; aucune machine payante (V3, X7) |
| Un résultat de recherche est lu comme un résultat qualifié | Statut de recherche sur chaque sortie, vérifié par un test ; constante produit « tout résultat dit ce qui le prouve » |
| Le code tiers de comparaison est sous licence copyleft | Exécuté en image figée, jamais lu ni lié ; aucun de ses fichiers n'entre dans le dépôt (X1) |
| Les critères bougent pour faire réussir l'essai | Pré-enregistrement versionné avant le code, relu par le contradicteur ; un critère ne change jamais dans la PR qui le fait passer |

## 10. Ce qui ferait changer l'ordre

| Événement | Effet |
|---|---|
| Un avis du porteur du projet | Il peut avancer, reporter ou abandonner l'essai, ou le prolonger au-delà de sa boîte |
| L'essai échoue | Aucun effet sur les autres phases : D4b est hors du chemin critique |
| L'essai réussit | Des lignes `à l'étude` sont proposées dans la clôture ; leur passage à `prévu` revient au porteur du projet |

## 11. Affermissement du plan

À l'entrée de la phase, le pilote transforme cette esquisse en plan `prêt` : lots au grain de [conventions.md](conventions.md), section 5.2, boîte de temps de l'essai, configuration visée parmi les trois de F-LOC-004, cas de laboratoire et code tiers retenus. Le contradicteur relit le plan affermi avant le premier lot. Le pilote réexamine aussi le tableau de la section 10 et écrit sa conclusion en tête du plan.

## 12. Nettoyage de fin de phase

`scripts/clean.sh phase` : en plus du nettoyage commun, les conteneurs du code tiers et ses images qui ne servent plus de référence, les champs 3D et les maillages intermédiaires qui ne sont pas des preuves. Le rapport de recherche, le pré-enregistrement et les références restent. Le compte rendu est collé dans la section « Clôture ».

## 13. Clôture

À remplir par le pilote quand la porte passe (voir [conventions.md](conventions.md), section 5.6).
