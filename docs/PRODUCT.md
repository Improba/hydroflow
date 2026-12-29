# HydroFlow : référence du produit

Ce document dit **quoi** est HydroFlow : toutes ses fonctionnalités, livrées ou à venir, avec leur statut. C'est la référence absolue du produit. `README.md` explique pourquoi et pour qui, `AGENTS.md` dit comment travailler dans le dépôt, et le reste de `docs/` porte le détail.

- **Emplacement :** `docs/PRODUCT.md`.
- **Dernière mise à jour :** 29 décembre 2026 (ajout des vagues et du modèle à précision adaptable).
- **État du produit :** rien n'est encore développé. Ce document décrit le produit visé jusqu'à la version alpha.
- **Nom :** « HydroFlow » est un nom de travail, à vérifier avant toute démonstration externe.

**Règle de préséance.** En cas de contradiction, l'ordre est : ce document, puis les décisions d'architecture (`docs/architecture/adr/`), puis le plan de la phase (`docs/plans/`). Le document le plus bas dans cet ordre est corrigé. Les documents de conception d'origine ne font plus autorité et restent hors du dépôt.

**À quoi sert ce document.** Le projet est mené par des agents IA qui ne partagent pas de mémoire. Ce fichier est leur référence commune : il évite que chacun réinvente le produit, et il empêche le produit de grossir sans décision. Ce qui n'y figure pas ne se développe pas (section 7).

## 1. Le produit en une page

### 1.1. La promesse

HydroFlow est un environnement de simulation hydraulique à surface libre : il calcule où va l'eau, à quelle hauteur, à quelle vitesse et en combien de temps, sur un terrain décrit par des données. Une même étude peut être préparée, lancée, lue et comparée dans une interface, en ligne de commande, par une API ou par un agent IA, avec les mêmes résultats. Chaque résultat garde la trace de ses données, de ses hypothèses et des preuves qui le soutiennent.

En une phrase : une étude hydraulique, plusieurs niveaux de détail, un seul environnement, et une chaîne de preuves vérifiable. L'ambition, détaillée en section 1.5 : calculer une vallée réelle au pas des données de terrain, sur sa propre machine, à la vitesse des meilleurs codes publiés.

### 1.2. Les utilisateurs et leurs questions

| Utilisateur | Sa question | Ce qu'il obtient | Domaines |
|---|---|---|---|
| Hydraulicien fluvial | Comment évoluent les hauteurs d'eau et les débits sur un tronçon ? | Cartes de hauteur et de vitesse, courbes, profils | 4.1, 4.2, 4.6 |
| Ingénieur d'études | Que change une modification du terrain ou des conditions d'écoulement ? | Comparaison de deux variantes, écarts chiffrés, hypothèses | 4.7 |
| Responsable de campagne | Comment explorer de nombreuses variantes avec un budget de calcul donné ? | Lot de calculs, résultats comparables, temps et coût (à l'étude) | 4.5 |
| Spécialiste des écoulements locaux | Quels phénomènes demandent plus que le modèle 2D ? | Étude locale, surface libre, coupes, sondes (à l'étude) | 4.4 |
| Ingénieur qui travaille avec un agent IA | Comment préparer, rejouer et documenter une étude sans gestes répétitifs ? | Fichier d'étude, résultats structurés, rejeu à l'identique | 4.8 à 4.11 |

Six personas détaillent ces utilisateurs pour les maquettes et les tests d'usage : [design/personas.md](design/personas.md).

### 1.3. Le parcours principal

Ce parcours est l'étalon du produit. Une fonctionnalité qui ne le sert pas est `à l'étude` ou `écarté`.

1. Ouvrir un exemple fourni, ou créer une étude sur une zone.
2. Importer le terrain, voir d'où viennent les données et ce qui leur manque.
3. Fixer les conditions et les paramètres, faire contrôler l'étude, estimer le calcul.
4. Lancer le calcul sur sa machine et suivre sa progression.
5. Lire les résultats : carte, temps, courbes, coupe, diagnostics de qualité.
6. Dupliquer l'étude en variante, comparer, exporter.
7. Rejouer la même étude en ligne de commande, par l'API ou par un agent, et retrouver les mêmes résultats.

Cible d'usage, à mesurer et non acquise : ouvrir un exemple, lancer un calcul, lire une courbe et comparer deux variantes en moins de dix minutes, sans lire de manuel. Sur le terrain de l'utilisateur et non sur un exemple fourni, la cible est celle de l'objectif CAP-3 (section 1.5).

### 1.4. Ce que le produit n'est pas

- Ce n'est pas un outil de prévision pluie-débit : les apports d'eau sont fournis par des données ou par un modèle extérieur.
- Ce n'est pas un outil de pilotage en temps réel, ni un outil qualifié pour des décisions de sûreté ou pour un usage réglementaire. Il sert des études hors ligne.
- Ce n'est pas une CFD 3D généraliste, ni la copie d'un logiciel historique.
- Ce n'est pas un assistant qui estime des résultats : aucun chiffre ne vient d'un modèle de langage.
- Ce n'est pas un service en ligne à comptes : il tourne sur la machine de l'utilisateur ou sur un serveur que son organisation maîtrise.

### 1.5. Le cap

Cette section dit jusqu'où le produit doit aller. Elle donne une direction, pas une autorisation : seuls les statuts du catalogue autorisent un développement. Ses chiffres sont des cibles, jamais des résultats acquis. Ils se mesurent sur des cas publics nommés et des machines décrites, à précision comparable, et se révisent à chaque porte de phase.

**L'objectif global.** Un ingénieur, ou un agent qu'il dirige, part d'une vallée réelle et obtient dans l'heure une étude comparée, calculée au pas des données de terrain sur sa propre machine, dont chaque chiffre peut être rejoué et vérifié par un tiers.

En clair : la vitesse des meilleurs codes publiés, une preuve que chacun peut refaire chez soi, et le chemin le plus court entre le terrain et la comparaison. Un effet visuel sans calcul à la hauteur ne compte pas : le cap commence par le code de calcul.

**L'ambition scientifique.** Un seul modèle mathématique qui suit l'écoulement à grande et à petite échelle, avec une précision adaptable. L'utilisateur choisit une précision plutôt qu'un modèle 1D, 2D ou 3D. L'outil propose alors les zones à affiner, les montre et les justifie ; l'ingénieur les valide ou les corrige. L'erreur estimée est affichée, avec le domaine où cette estimation est fiable. Après un choc, comme un front de rupture, l'erreur ne se garantit pas : le produit le dit au lieu de l'afficher comme acquise. C'est une cible, pas un acquis : sa faisabilité est étudiée en R0, et le premier solveur reste le 2D. Les paliers ci-dessous ne l'attendent pas, et aucun choix fait pour eux ne doit la fermer.

**Les vagues.** Le produit doit savoir calculer une vague, sous trois formes. Les trois font partie de la cible ; elles arrivent l'une après l'autre. L'étude peut changer le moyen, pas l'intention.

| Vague | Exemples | Moyen envisagé | Quand | Lignes |
|---|---|---|---|---|
| Longue | Onde de rupture d'un ouvrage, crue rapide, submersion par un tsunami | Modèle 2D | Dès le premier solveur | F-2D-008 |
| Courte | Houle, vague d'impulsion dans une retenue, intumescence et mascaret ondulé dans un canal | Modèle en couches, non hydrostatique. Le produit calcule la propagation de la vague ; sa création par un glissement de terrain demande un fond mobile, aujourd'hui hors périmètre | Palier 3 | F-LOC-006, F-LOC-008 |
| Qui déferle ou qui frappe | Déferlement, impact sur un ouvrage, efforts subis | 3D local | Palier 4, le plus lointain | F-LOC-007 |

**Les objectifs mesurables.**

| N° | Objectif | Cible | Mesure |
|---|---|---|---|
| CAP-1 | Vitesse et taille | Dix millions de mailles et une crue de 24 heures en moins de 15 minutes sur une station à une carte graphique ; un million de mailles en moins d'une heure sur un portable sans carte graphique ; cent millions de mailles en une nuit sur une seule machine | Rapport de mesure versionné |
| CAP-2 | Justesse prouvée | Tous les cas applicables des corpus publics retenus réussis avec des seuils fixés d'avance, dont au moins deux cas réels avec mesures ; toute la validation rejouée par l'utilisateur en une commande | Matrice de validation, échecs conservés |
| CAP-3 | Du terrain au résultat | D'une zone tracée sur la carte à la comparaison de deux variantes en moins de 30 minutes, dont moins de 10 minutes de gestes, sans manuel | Parcours chronométré sur la machine de référence |
| CAP-4 | Plusieurs échelles | Dans la même étude, un zoom local au moins quatre fois plus fin, alimenté par le calcul d'ensemble, avec le bilan du transfert ; une étude locale confrontée à des mesures de laboratoire publiées. C'est le premier pas vers le modèle à précision adaptable | Bilan de transfert, erreur chiffrée |
| CAP-5 | Étude menée par un agent | À partir d'une zone, de conditions et d'une question : au moins vingt variantes préparées, calculées et comparées, et une synthèse dont chaque chiffre renvoie à un dossier de calcul | Rejeu par un tiers, contrôle de l'origine de chaque chiffre |
| CAP-6 | Précision choisie | L'utilisateur fixe une précision ; l'outil propose où affiner, à grande comme à petite échelle, l'ingénieur valide, et le calcul affiche l'erreur estimée, avec son domaine de fiabilité. Cible chiffrée à fixer à la porte R0, d'après l'étude de faisabilité | Erreur estimée confrontée à l'erreur réelle, sur des cas à solution connue, écoulements lisses et écoulements avec choc séparés |

D'où viennent ces cibles. Dix millions de mailles en un quart d'heure, c'est le niveau qu'un code de recherche publie fin 2026 sur une carte graphique : la cible est la parité avec l'état de l'art, pas un dépassement. Les autres seuils (portable, cent millions de mailles, quatre fois plus fin, vingt variantes, trente minutes) sont des propositions : ils seront confirmés ou corrigés par une mesure sur le premier solveur, puis par l'essai sur carte graphique.

**Les paliers.** Après le premier démonstrateur (D2), l'effet se construit par paliers, dans cet ordre de valeur.

| Palier | Ce que vit l'utilisateur | Objectifs servis |
|---|---|---|
| Premier démonstrateur | Une étude sur un terrain réel, prouvée et rejouable, dont une vague longue (onde de rupture) | CAP-2 en partie, CAP-3 sur un exemple |
| 1. La vallée au mètre | Un calcul dix fois plus grand en quelques minutes, sur son terrain, avec ses ouvrages et son terrain modifié, face aux mesures | CAP-1, CAP-2, CAP-3 |
| 2. Cent variantes dans la nuit | Une étude menée par un agent, une campagne lue comme un tout, une synthèse qui renvoie à ses calculs | CAP-5 |
| 3. Le zoom local prouvé | Une zone plus fine dans la même étude, puis une étude locale confrontée à des mesures de laboratoire, dont la propagation d'une vague courte (houle, vague d'impulsion, intumescence) | CAP-4, CAP-6 selon l'étude de faisabilité |
| 4. La vague sur l'ouvrage | Une vague qui déferle ou qui frappe un ouvrage, un évacuateur, un écoulement sous vanne, calculés en 3D local et confrontés à des mesures. C'est le palier le plus lointain : il commence par un essai borné, et son statut de recherche reste affiché tant qu'il n'est pas prouvé | Aucun objectif chiffré tant que le palier 3 n'est pas atteint |

**Ce que le cap ne change pas.** Les cinq constantes et le hors périmètre restent entiers. Le cap ne fait entrer aucune ligne en `prévu` par lui-même : il aide à choisir, à chaque porte de phase, les lignes `à l'étude` à engager. Une idée qui ne sert aucun objectif CAP et ne sert pas le parcours principal reste `à l'étude` ou est écartée.

## 2. Constantes produit

Cinq invariants. Une idée qui en casse un est refusée ou repensée.

1. **Un seul moteur, un seul fichier d'étude.** L'interface, la CLI, l'API et le MCP appellent le même calcul avec le même contrat. La même étude donne les mêmes résultats partout.
2. **Les chiffres viennent du calcul.** Un agent IA peut préparer, lancer et lire une étude. Il ne produit jamais un résultat hydraulique à la place du moteur.
3. **Tout résultat dit d'où il vient et ce qui le prouve.** Données, hypothèses, version du moteur, cas de validation et limites sont attachés au résultat. Un résultat partiel ou invalide n'est jamais montré comme un résultat valide.
4. **L'outil ne décide pas à la place de l'ingénieur.** Rien n'est prérempli sans le dire. Les valeurs par défaut sont visibles, justifiées et modifiables. Aucune donnée n'est corrigée en silence, aucune physique n'est changée à son insu : quand le calcul adapte sa précision, c'est à sa demande, sur une proposition qu'il a vue et validée.
5. **Le moteur est indépendant et fonctionne en local.** Aucun logiciel hydraulique tiers, aucun compte et aucun service externe ne sont nécessaires pour calculer.

## 3. Lire le catalogue

**Qu'est-ce qu'une fonctionnalité.** C'est ce qu'un utilisateur peut nommer sur une surface : interface, CLI, API ou MCP. Tout le reste (structure du code, outillage, contrôles, performances internes) est « technique » et n'a pas de ligne ici.

**Les colonnes.**

| Colonne | Contenu |
|---|---|
| Identifiant | `F-<DOMAINE>-<numéro>`, stable, jamais réutilisé, même après un refus |
| Fonctionnalité | Une ligne, du point de vue de l'utilisateur |
| Statut | Un des cinq mots ci-dessous |
| Phase | Phase de première livraison. Si une surface arrive plus tard, la ligne le dit |
| Surfaces | Interface, CLI, API, MCP |
| Preuve | Avant la livraison : la preuve qui sera exigée. À la livraison : le lien vers le test ou le rapport |
| Détail | Emplacement du détail, depuis la racine du dépôt. Le chemin devient un lien quand le fichier existe |

**Les statuts.** Le vocabulaire est fermé.

| Statut | Sens |
|---|---|
| `livré` | Utilisable sur les surfaces indiquées, avec une preuve citée |
| `en cours` | Un lot ouvert la développe, dans le plan de la phase |
| `prévu` | Dans le périmètre engagé : aujourd'hui jusqu'au premier démonstrateur (phase D2), ensuite la phase en cours et la suivante |
| `à l'étude` | Envisagée, décrite en une ligne courte, sans détail. Aucun développement n'est autorisé |
| `écarté` | Refusée, avec sa raison en section 5. Seul le porteur du projet écarte une ligne ou la rouvre |

Aujourd'hui aucune ligne n'est `livré` ni `en cours`. Les lignes `prévu` de cette version sont en vigueur : les agents avancent avec, et le porteur peut les changer à tout moment.

**Les phases.**

| Phase | Ce qu'elle apporte au produit |
|---|---|
| S0 | Socle du dépôt : fichiers de tête et contrôles. Aucune fonctionnalité |
| R0 | Consolidation : science, données, essais techniques, maquettes. Aucune fonctionnalité |
| D0 | Fondations : fichier d'étude, dossier de calcul, CLI, API et MCP local, sur un cas factice |
| D1 | Solveur 2D, prouvé cas par cas |
| D2 | Studio et première étude sur un terrain réel : premier démonstrateur |
| C1 | Campagnes de calculs, en local puis sur un cluster |
| D3 | Modèle 1D et emboîtement |
| D4a | Modèle local non hydrostatique |
| D4b | CFD 3D : un essai de recherche borné |
| D5 | Passage à l'échelle |
| D6 | Version alpha intégrée |

Après D2, l'ordre suit le cap (section 1.5) : d'abord la vitesse (D5, avec C1 en parallèle de D2), puis D3, l'alpha (D6), D4a, et D4b en essai de recherche. Le porteur peut changer cet ordre. La valeur `non placée` désigne une capacité qu'aucune phase ne porte encore. La valeur `aucune` va avec le statut `écarté`.

## 4. Catalogue des fonctionnalités

### 4.1. Projet et données

| Identifiant | Fonctionnalité | Statut | Phase | Surfaces | Preuve | Détail |
|---|---|---|---|---|---|---|
| F-PRJ-001 | Décrire une étude dans un seul fichier lisible (terrain, hypothèses, conditions, options de calcul), le même pour toutes les surfaces. | prévu | D0 | CLI, API, MCP | Même fichier accepté par la CLI et par l'API, empreintes égales | `docs/contracts/` |
| F-PRJ-002 | Faire contrôler une étude avant le calcul : paramètres manquants, unités, incohérences, avec un message qui dit quoi corriger (écran dédié en D2). | prévu | D0 | Interface, CLI, API, MCP | Tests de la validation sur des études fautives | `docs/plans/d0.md` |
| F-PRJ-003 | Ouvrir un exemple fourni et prêt à calculer : un cas synthétique sans aucun service en ligne, et un cas sur données publiques. | prévu | D2 | Interface, CLI | Les deux exemples rejoués par la CLI avec les mêmes empreintes | `docs/guides/` |
| F-PRJ-004 | Importer un terrain depuis un fichier d'altitudes, avec son système de coordonnées et sa référence d'altitude. | prévu | D2 | Interface, CLI, API, MCP | Import reproductible sur un extrait réel | `docs/data/sources.md` |
| F-PRJ-005 | Récupérer le relief d'une zone depuis une première source publique française, avec un cache local. | prévu | D2 | Interface, CLI | Licence et empreinte inscrites au manifeste | `docs/data/sources.md` |
| F-PRJ-006 | Fournir le fond du cours d'eau (bathymétrie), ou déclarer une hypothèse de fond qui reste signalée à l'écran et dans les résultats. | prévu | D2 | Interface, CLI | Test : l'hypothèse apparaît à l'écran et au manifeste | `docs/plans/d2.md` |
| F-PRJ-007 | Voir la provenance et la qualité de chaque donnée : source, licence, date, empreinte, transformations, lacunes et zones sans valeur. | prévu | D2 | Interface, CLI, API, MCP | Rapport de qualité produit pour les deux exemples | `docs/data/sources.md` |
| F-PRJ-008 | Délimiter la zone de calcul et placer des sondes et des sections, sur la carte ou dans le fichier d'étude. | prévu | D2 | Interface, CLI | Test de bout en bout | `docs/design/` |
| F-PRJ-009 | Dupliquer une étude en variante et en modifier les paramètres, sans toucher à l'étude d'origine. | prévu | D2 | Interface, CLI, API, MCP | Test de bout en bout | `docs/plans/d2.md` |
| F-PRJ-010 | S'appuyer sur le réseau hydrographique public pour tracer un bief. | à l'étude | D3 | Interface, CLI | | |
| F-PRJ-011 | Récupérer les mesures publiques de débit et de hauteur d'une station, pour fixer les conditions aux bords et confronter le calcul. | à l'étude | D5 | Interface, CLI | | |
| F-PRJ-012 | Ajuster automatiquement les données ou les paramètres pour coller à une observation. | écarté | aucune | | | Section 5 |
| F-PRJ-013 | Modifier le terrain d'une variante (digue, remblai, déblai, brèche), avec un tracé documenté et sans toucher au terrain d'origine. | à l'étude | D5 | Interface, CLI | | |
| F-PRJ-014 | Caler un paramètre sur des mesures, à la demande, avec un aperçu à accepter ou refuser, les cas de calage restant séparés des cas de contrôle. | à l'étude | non placée | Interface, CLI | | |
| F-PRJ-015 | Utiliser d'autres sources publiques : occupation du sol, relief hors de France. | à l'étude | non placée | Interface, CLI | | |

### 4.2. Modèle 2D

Le modèle 2D calcule l'eau sur un terrain en supposant la pression hydrostatique : il ne résout pas les variations sur la verticale. Ses limites sont publiées avec lui (F-QUA-004).

| Identifiant | Fonctionnalité | Statut | Phase | Surfaces | Preuve | Détail |
|---|---|---|---|---|---|---|
| F-2D-001 | Calculer au cours du temps la hauteur d'eau et la vitesse moyenne sur un terrain, y compris l'avancée et le retrait de l'eau sur sol sec (interface en D2). | prévu | D1 | Interface, CLI, API, MCP | Cas non négociables réussis : équilibres, positivité, bilans, convergence | `docs/science/models/` |
| F-2D-002 | Fixer l'état de départ et les conditions aux bords : débit ou niveau imposé, constant ou variable dans le temps, en entrée et en sortie (interface en D2). | prévu | D1 | Interface, CLI, API, MCP | Cas d'écoulement uniforme et de conditions fluviales | `docs/science/models/` |
| F-2D-003 | Régler le frottement du fond par zone, avec une valeur par défaut visible et sa source (interface en D2). | prévu | D1 | Interface, CLI, API, MCP | Cas avec frottement, dont la lame mince sur forte pente | `docs/science/models/` |
| F-2D-004 | Demander une précision supérieure (schéma d'ordre 2), si l'essai erreur contre coût le justifie. | à l'étude | D1 | CLI, API, MCP | | |
| F-2D-005 | Représenter des ouvrages par des lois (seuils, vannes, ponts). | à l'étude | D5 | Interface, CLI | | |
| F-2D-006 | Calculer une zone locale plus fine dans la même étude (blocs emboîtés), alimentée par le calcul d'ensemble, avec le bilan du transfert. | à l'étude | D3 | Interface, CLI | | |
| F-2D-007 | Utiliser un maillage non structuré ou adaptatif. | à l'étude | non placée | Interface, CLI | | |
| F-2D-008 | Calculer une vague longue : onde de rupture d'un ouvrage, crue rapide, submersion par un tsunami, avec son front, son temps d'arrivée et sa hauteur maximale (interface en D2). | prévu | D1 | Interface, CLI, API, MCP | Ruptures de barrage sur fond mouillé et sur fond sec réussies ; un cas avec mesures conservé, réussi ou non | `docs/science/models/` |

### 4.3. Modèle 1D et emboîtement

| Identifiant | Fonctionnalité | Statut | Phase | Surfaces | Preuve | Détail |
|---|---|---|---|---|---|---|
| F-1D-001 | Calculer les niveaux et les débits le long d'un bief décrit par ses sections en travers. | à l'étude | D3 | Interface, CLI, API, MCP | | |
| F-1D-002 | Emboîter un bief 1D et une zone 2D dans un seul sens : un calcul fournit les conditions de bord de l'autre, avec un contrôle de validité de l'interface et un bilan du transfert. | à l'étude | D3 | Interface, CLI, API, MCP | | |
| F-1D-003 | Calculer un réseau de biefs avec confluences. | à l'étude | non placée | Interface, CLI | | |
| F-1D-004 | Coupler deux modèles dans les deux sens, avec des échanges à chaque pas de temps. | écarté | aucune | | | Section 5 |
| F-1D-005 | Laisser l'outil changer de modèle ou de physique à l'insu de l'ingénieur. | écarté | aucune | | | Section 5 |

### 4.4. Modèles locaux

Deux chantiers distincts, à ne pas confondre : un modèle en couches qui prolonge le 2D (D4a), et un calcul 3D local, qui commence par un essai de recherche borné (D4b). Aucun ne démarre avant que le modèle 2D ait passé ses preuves. Les vagues courtes relèvent du premier, les vagues qui déferlent ou frappent un ouvrage du second.

| Identifiant | Fonctionnalité | Statut | Phase | Surfaces | Preuve | Détail |
|---|---|---|---|---|---|---|
| F-LOC-001 | Étudier un écoulement local où la pression n'est plus hydrostatique (déversoir à crête large, ressaut ondulé, courbure modérée), avec un modèle en couches. | à l'étude | D4a | Interface, CLI, API, MCP | | |
| F-LOC-002 | Préparer et visualiser une étude locale sans géoréférencement (géométrie de laboratoire) dans une scène 3D sommaire : surface libre, coupes, sondes. | à l'étude | D4a | Interface | | |
| F-LOC-003 | Alimenter une étude locale par les résultats d'un calcul 2D, dans un seul sens. | à l'étude | D4a | Interface, CLI | | |
| F-LOC-004 | Calculer en 3D complet un cas borné (jet, nappe décollée, écoulement sous vanne), avec un statut de recherche affiché sur chaque résultat. | à l'étude | D4b | CLI | | |
| F-LOC-005 | Offrir une CFD 3D généraliste, à parité avec les suites industrielles. | écarté | aucune | | | Section 5 |
| F-LOC-006 | Calculer la propagation d'une vague courte, que le modèle 2D ne sait pas porter : houle, vague d'impulsion dans une retenue. La vague est donnée au départ : sa création par un glissement de terrain n'est pas calculée (section 5). | à l'étude | D4a | Interface, CLI, API, MCP | | |
| F-LOC-007 | Calculer en 3D local une vague qui déferle ou qui frappe un ouvrage, avec les efforts qu'il subit. | à l'étude | D4b | CLI | | |
| F-LOC-008 | Calculer une intumescence ou un mascaret ondulé dans un canal. | à l'étude | D4a | Interface, CLI, API, MCP | | |

### 4.5. Exécution et campagnes

| Identifiant | Fonctionnalité | Statut | Phase | Surfaces | Preuve | Détail |
|---|---|---|---|---|---|---|
| F-EXE-001 | Lancer un calcul sur sa machine, suivre sa progression réelle et ses avertissements, retrouver la liste de ses calculs (interface en D2). | prévu | D0 | Interface, CLI, API, MCP | Cas factice exécuté par la CLI et par l'API | `docs/plans/d0.md` |
| F-EXE-002 | Annuler un calcul en cours ; chaque calcul garde un état sans ambiguïté : en attente, en cours, terminé, échoué, annulé ou interrompu (interface en D2). | prévu | D0 | Interface, CLI, API, MCP | Tests des transitions d'état | `docs/plans/d0.md` |
| F-EXE-003 | Reprendre un calcul interrompu depuis son dernier point de reprise. | prévu | D1 | CLI, API, MCP | Test : la reprise donne les mêmes champs que le calcul d'une traite | `docs/plans/d1.md` |
| F-EXE-004 | Fixer les ressources d'un calcul : nombre de cœurs et durée maximale (interface en D2). | prévu | D1 | Interface, CLI, API, MCP | Test d'identité des résultats de 1 à N cœurs | `docs/plans/d1.md` |
| F-EXE-005 | Obtenir avant le lancement une estimation : nombre de mailles et de pas, durée, mémoire, taille des résultats. | prévu | D2 | Interface, CLI, API, MCP | Estimation comparée au calcul réel sur les exemples | `docs/plans/d2.md` |
| F-EXE-006 | Lancer une campagne de calculs indépendants sur sa machine et récupérer des résultats comparables, avec le temps et le coût de chacun. | à l'étude | C1 | CLI, API, MCP | | |
| F-EXE-007 | Envoyer une campagne sur un cluster : lot produit par la CLI pour l'ordonnanceur du site, puis suivi, annulation, collecte et vérification. | à l'étude | C1 | CLI | | |
| F-EXE-008 | Choisir la cible d'exécution depuis le studio : machine locale, serveur ou cluster. | à l'étude | non placée | Interface | | |
| F-EXE-009 | Accélérer un calcul avec une carte graphique, à précision comparable, jusqu'à une vallée entière au pas des données de terrain. | à l'étude | D5 | Interface, CLI, API | | |
| F-EXE-010 | Répartir un seul grand calcul sur plusieurs nœuds, si un cas réel dépasse un nœud. | à l'étude | D5 | CLI | | |
| F-EXE-011 | Fournir un ordonnanceur de calcul propre à HydroFlow. | écarté | aucune | | | Section 5 |
| F-EXE-012 | Lire une campagne comme un tout : enveloppes, fréquence de submersion, sensibilité aux paramètres. | à l'étude | C1 | Interface, CLI, MCP | | |
| F-EXE-013 | Reprendre depuis le studio un calcul interrompu. | à l'étude | D2 | Interface | | |

### 4.6. Studio et visualisation

Le studio est l'interface unique d'HydroFlow. Les choix du moteur de rendu, du cadre d'interface et de la bibliothèque de courbes sont ouverts (section 6) : les lignes décrivent la fonction rendue.

| Identifiant | Fonctionnalité | Statut | Phase | Surfaces | Preuve | Détail |
|---|---|---|---|---|---|---|
| F-STU-001 | Accueil : ouvrir une étude existante, choisir un exemple, créer une étude. | prévu | D2 | Interface | Parcours déroulé par un agent qui pilote un navigateur | `docs/design/` |
| F-STU-002 | Travailler dans un studio unique : vue centrale, arbre de l'étude, panneau des propriétés et des diagnostics, panneau des résultats avec la ligne de temps. | prévu | D2 | Interface | Chaque écran conforme à sa maquette passée en revue | `docs/design/` |
| F-STU-003 | Voir et modifier chaque valeur par défaut, avec sa justification ; les réglages avancés sont repliés, jamais cachés. | prévu | D2 | Interface | Test : aucune valeur par défaut sans justification affichée | `docs/design/` |
| F-STU-004 | Lire les résultats sur la carte : hauteur d'eau, vitesse, étendue en eau, avec unités, légende et palette lisible par tous. | prévu | D2 | Interface | Test de bout en bout sur les deux exemples | `docs/design/` |
| F-STU-005 | Parcourir le temps avec un curseur et animer les résultats ; toute interpolation d'affichage est signalée. | prévu | D2 | Interface | Test de bout en bout | `docs/design/` |
| F-STU-006 | Lire des courbes synchronisées avec la carte et le temps : hauteur et vitesse en un point, débit à travers une section. | prévu | D2 | Interface | Courbes égales aux séries exportées | `docs/design/` |
| F-STU-007 | Tracer une coupe et un profil en long. | prévu | D2 | Interface | Test de bout en bout | `docs/design/` |
| F-STU-008 | Choisir entre une vue en relief, signalée comme la vue d'un calcul 2D, et une vue plane légère pour une machine modeste. | à l'étude | D2 | Interface | | |
| F-STU-009 | Afficher la carte des maxima atteints (hauteur, vitesse) sur la durée du calcul. | prévu | D2 | Interface | Carte égale aux maxima calculés depuis les champs exportés | `docs/design/` |
| F-STU-010 | Afficher un fond de carte, par un service externe que l'on peut couper d'un geste. | prévu | D2 | Interface | Test : studio utilisable service coupé | `docs/design/` |
| F-STU-011 | Rendre l'eau de façon photoréaliste. | écarté | aucune | | | Section 5 |
| F-STU-012 | Afficher les vecteurs de vitesse et chercher un lieu par son nom. | à l'étude | D2 | Interface | | |
| F-STU-013 | Afficher sur la carte l'instant d'arrivée de l'eau et la durée de submersion. | à l'étude | D2 | Interface | | |
| F-STU-014 | Voir dans le studio la commande qui rejoue en ligne de commande l'action en cours. | à l'étude | D2 | Interface | | |

### 4.7. Comparaison et export

| Identifiant | Fonctionnalité | Statut | Phase | Surfaces | Preuve | Détail |
|---|---|---|---|---|---|---|
| F-CMP-001 | Comparer deux calculs et obtenir des écarts chiffrés sur les grandeurs communes. | prévu | D0 | CLI, API, MCP | Comparaison de deux calculs du cas factice | `docs/plans/d0.md` |
| F-CMP-002 | Comparer deux variantes dans le studio : côte à côte ou superposées, temps commun, carte et courbes d'écart, tableau des hypothèses qui diffèrent. | prévu | D2 | Interface | Écarts affichés égaux à ceux de la CLI | `docs/design/` |
| F-CMP-003 | Exporter les séries et les courbes en tableau (CSV). | prévu | D2 | Interface, CLI, API, MCP | Fichier relu par un outil tiers | `docs/guides/` |
| F-CMP-004 | Exporter les champs calculés dans un format ouvert, lisible par les outils scientifiques et cartographiques courants. | prévu | D2 | Interface, CLI, API | Fichier relu par deux outils tiers | `docs/contracts/` |
| F-CMP-005 | Exporter l'étude complète (fichier d'étude, références des données, manifeste) pour la rejouer ailleurs. | prévu | D2 | Interface, CLI, API | Rejeu sur une autre machine, mêmes empreintes | `docs/guides/` |
| F-CMP-006 | Produire une synthèse d'étude reproductible : hypothèses, résultats clés, provenance, limites, chaque chiffre renvoyant à son dossier de calcul. | à l'étude | C1 | Interface, CLI, MCP | | |
| F-CMP-007 | Superposer des mesures aux résultats calculés. | à l'étude | D5 | Interface | | |
| F-CMP-008 | Proposer d'autres formats d'export avant qu'un utilisateur en exprime le besoin. | écarté | aucune | | | Section 5 |
| F-CMP-009 | Transmettre une étude avec ses résultats, pour qu'un tiers la lise sans la recalculer ni la modifier. | à l'étude | non placée | Interface, CLI | | |

### 4.8. Ligne de commande (CLI)

Les capacités elles-mêmes sont dans les autres domaines, avec « CLI » dans la colonne Surfaces. Ce tableau porte ce qui est propre à la surface. Il en va de même pour l'API et le MCP.

| Identifiant | Fonctionnalité | Statut | Phase | Surfaces | Preuve | Détail |
|---|---|---|---|---|---|---|
| F-CLI-001 | Dérouler le parcours principal sans serveur ni interface : valider, lancer, inspecter, comparer (puis estimer et exporter en D2). | prévu | D0 | CLI | Les quatre commandes fonctionnent sur le cas factice | `docs/guides/` |
| F-CLI-002 | Brancher la CLI dans un script : résultats lisibles par un programme sur la sortie standard, journaux à part, codes de sortie documentés, aucune question posée. | prévu | D0 | CLI | Tests des sorties et des codes de sortie | `docs/guides/` |
| F-CLI-003 | Rejouer à l'identique, en ligne de commande, une étude préparée dans l'interface. | prévu | D2 | CLI | Mêmes empreintes de champs entre l'interface et la CLI | `docs/plans/d2.md` |

### 4.9. API

| Identifiant | Fonctionnalité | Statut | Phase | Surfaces | Preuve | Détail |
|---|---|---|---|---|---|---|
| F-API-001 | Piloter le moteur par une API HTTP locale et versionnée, qui offre les mêmes opérations que la CLI et dont la description est publiée. | prévu | D0 | API | Empreintes égales entre la CLI et l'API ; description comparée au code | `docs/contracts/` |
| F-API-002 | Suivre un calcul par des événements de progression, sans interroger en boucle. | prévu | D0 | API | Test sur le cas factice | `docs/contracts/` |
| F-API-003 | Récupérer les résultats volumineux à part, en binaire, par référence et empreinte. | prévu | D0 | API | Test : aucun champ transmis dans une réponse textuelle | `docs/contracts/` |

### 4.10. MCP (agents IA)

Le MCP est la surface par laquelle un agent IA utilise HydroFlow. Il offre les mêmes opérations et les mêmes contrôles que la CLI et l'API. HydroFlow reste entièrement utilisable sans agent.

| Identifiant | Fonctionnalité | Statut | Phase | Surfaces | Preuve | Détail |
|---|---|---|---|---|---|---|
| F-MCP-001 | Confier le parcours principal à un agent par un serveur MCP local : valider, lancer, suivre, inspecter, comparer, avec tout client MCP et sans dépendre d'un fournisseur d'IA. | prévu | D0 | MCP | Parcours déroulé par un agent sur le cas factice | `docs/contracts/` |
| F-MCP-002 | Lancer un calcul long sans bloquer l'agent : identifiant rendu aussitôt, état interrogeable, pas de calcul lancé deux fois. | prévu | D0 | MCP | Test de double soumission | `docs/contracts/` |
| F-MCP-003 | Faire découvrir à un agent les modèles disponibles, leurs limites et les cas de référence. | prévu | D1 | MCP | Réponses égales au contenu des fiches de modèle | `docs/contracts/` |
| F-MCP-004 | Recevoir des réponses bornées : résumés, séries de sondes et références vers les fichiers, jamais un champ entier dans la conversation. | prévu | D2 | MCP | Test de taille maximale des réponses | `docs/contracts/` |
| F-MCP-005 | Voir le plan d'exécution, les ressources demandées et les hypothèses modifiées avant tout calcul coûteux ou toute modification durable. | prévu | D2 | MCP | Étude préparée et exécutée par un agent, comparée au parcours de l'interface | `docs/plans/d2.md` |
| F-MCP-006 | Utiliser le MCP à distance, avec authentification et droits par étude. | à l'étude | non placée | MCP | | |
| F-MCP-007 | Retrouver le journal de ce qu'un agent a fait sur une étude. | à l'étude | C1 | MCP, Interface | | |
| F-MCP-008 | Donner à un agent un accès libre au système de fichiers, aux secrets ou à un terminal. | écarté | aucune | | | Section 5 |

### 4.11. Traçabilité et qualité

| Identifiant | Fonctionnalité | Statut | Phase | Surfaces | Preuve | Détail |
|---|---|---|---|---|---|---|
| F-QUA-001 | Retrouver pour chaque calcul un dossier immuable et autonome : étude exacte, version du moteur, empreintes des données, options, ressources utilisées, avertissements, état final. | prévu | D0 | CLI, API, MCP | Dossier relu et rejoué sans autre fichier | `docs/contracts/` |
| F-QUA-002 | Rejouer une étude et retrouver les mêmes résultats, par la CLI comme par l'API (D0), et quel que soit le nombre de cœurs (D1). Entre processeur et carte graphique, l'écart tient dans une tolérance déclarée. | prévu | D0 | CLI, API, MCP | Empreintes des champs égales | `docs/science/protocol.md` |
| F-QUA-003 | Lire les diagnostics de chaque calcul : bilan de volume, hauteurs restées positives, pas de temps, avertissements expliqués (interface en D2). | prévu | D1 | Interface, CLI, API, MCP | Diagnostics recoupés par les cas de validation | `docs/science/models/` |
| F-QUA-004 | Consulter la fiche de chaque modèle : équations, hypothèses, domaine de validité, limites connues (interface en D2). | prévu | D1 | Interface, CLI, MCP | Fiche vérifiée par un moyen indépendant de son auteur | `docs/science/models/` |
| F-QUA-005 | Consulter la matrice et le rapport de validation : quel cas prouve quoi, réussi ou non, échecs conservés, et par quels moyens la vérification a été faite (interface en D2). | prévu | D1 | Interface, CLI, MCP | Matrice générée depuis les cas ; rapport versionné | `docs/science/validation.md` |
| F-QUA-006 | Reconnaître partout un résultat partiel, non convergé ou échoué : il est marqué comme tel et ne reçoit jamais le rendu d'un résultat valide. | prévu | D2 | Interface, CLI, API, MCP | Test de bout en bout sur un calcul interrompu | `docs/design/` |
| F-QUA-007 | Voir dans le studio ce qui est validé, ce qui sort du domaine de validité, et distinguer ce qui est mesuré, calculé ou supposé. | prévu | D2 | Interface | Écran conforme à sa maquette passée en revue | `docs/science/limits.md` |
| F-QUA-008 | Rejouer soi-même toute la validation en une commande, et obtenir la matrice des cas réussis et échoués sur sa propre machine. | à l'étude | D1 | CLI | | |
| F-QUA-009 | Consulter dans le studio le dossier d'un calcul : étude exacte, version du moteur, empreintes, options, ressources. | à l'étude | D2 | Interface | | |

### 4.12. Distribution et accès

| Identifiant | Fonctionnalité | Statut | Phase | Surfaces | Preuve | Détail |
|---|---|---|---|---|---|---|
| F-DIS-001 | Utiliser le studio dans un navigateur, servi par le moteur de sa propre machine, sans compte et sans accès depuis le réseau par défaut. | prévu | D2 | Interface | Test : accès refusé depuis une autre machine | `docs/guides/` |
| F-DIS-002 | Travailler sans service externe une fois les données présentes ; aucune géométrie, mesure ou coordonnée ne part chez un tiers sans accord explicite. | prévu | D2 | Interface, CLI | Exemple synthétique rejoué réseau coupé | `docs/guides/` |
| F-DIS-003 | Installer une application de bureau sous Linux et sous Windows, sans compte ni conteneur, avec le même studio et le même moteur. | à l'étude | D6 | Interface | | |
| F-DIS-004 | Disposer d'une version alpha installable et reproductible, livrée avec son rapport de validation et ses limites. | à l'étude | D6 | Interface, CLI, API, MCP | | |
| F-DIS-005 | Partager un serveur au sein d'une organisation : authentification, études privées, quotas. | à l'étude | non placée | Interface, API | | |
| F-DIS-006 | Ouvrir un service public en ligne, avec inscription, facturation ou place de marché. | écarté | aucune | | | Section 5 |
| F-DIS-007 | Travailler à plusieurs en même temps sur une même étude. | écarté | aucune | | | Section 5 |

### 4.13. Modèle à précision adaptable

C'est l'ambition scientifique du cap (section 1.5) : un seul modèle, de la grande à la petite échelle. Sa faisabilité est étudiée en R0. Tant qu'elle n'est pas établie, cette ligne ne se développe pas, et les modèles des domaines 4.2 à 4.4 restent le chemin du produit.

| Identifiant | Fonctionnalité | Statut | Phase | Surfaces | Preuve | Détail |
|---|---|---|---|---|---|---|
| F-ADP-001 | Choisir une précision plutôt qu'un modèle : un seul modèle suit l'écoulement à grande et à petite échelle ; l'outil propose les zones à affiner, les montre et les justifie, l'ingénieur valide ou corrige, et l'erreur estimée est affichée avec son domaine de fiabilité. | à l'étude | non placée | Interface, CLI, API, MCP | | |

## 5. Hors périmètre

Ces refus sont explicites, pour qu'aucun agent ne les rouvre par inadvertance. Tous sont datés du 29 décembre 2026. Un refus ne se lève que par décision du porteur, qui change alors la ligne et sa date.

### 5.1. Lignes écartées du catalogue

| Ce qui est refusé | Ligne | Raison |
|---|---|---|
| Ajustement automatique des données ou des paramètres | F-PRJ-012 | L'outil ne décide pas à la place de l'ingénieur (constante 4). Un calage silencieux fausse la preuve. Une correction faite à la main et documentée reste possible. |
| Couplage dans les deux sens | F-1D-004 | L'emboîtement à sens unique doit d'abord être prouvé. Conservation et stabilité à l'interface sont un sujet scientifique à part entière. |
| Changement de modèle ou de physique à l'insu de l'ingénieur | F-1D-005 | Aucune physique non qualifiée ne s'active seule, et l'outil ne raffine pas de lui-même. Ce qui reste permis et visé : une précision choisie par l'ingénieur, des zones à affiner proposées, montrées et justifiées, qu'il valide ou corrige (F-ADP-001). |
| CFD 3D généraliste | F-LOC-005 | Chantier d'une tout autre ampleur, qui absorberait le projet. Seul un cas borné, en recherche, est à l'étude (F-LOC-004). |
| Ordonnanceur de calcul maison | F-EXE-011 | Les ordonnanceurs des centres de calcul rendent déjà ce service. |
| Eau photoréaliste | F-STU-011 | Une eau photoréaliste n'est pas un calcul hydraulique. Le rendu ne doit pas suggérer une finesse qui n'a pas été calculée. |
| Formats d'export supplémentaires | F-CMP-008 | La première version tient en peu de formats, chacun testé. Chaque format ajouté est à maintenir. |
| Accès libre d'un agent au système | F-MCP-008 | Sécurité : un agent agit par des outils à paramètres autorisés, étude par étude. |
| Service public en ligne | F-DIS-006 | Aucun besoin confirmé. Le produit vit sur la machine de l'utilisateur ou sur un serveur de son organisation. |
| Travail simultané à plusieurs | F-DIS-007 | Aucun besoin confirmé. À rouvrir seulement sur demande d'utilisateurs réels. |

### 5.2. Sujets hors du produit

| Sujet | Raison |
|---|---|
| Prévision hydrologique pluie-débit | Le produit transporte l'eau, il ne prévoit pas les apports. Ils viennent de données ou d'un modèle extérieur. |
| Réseaux en charge et coups de bélier | Physique distincte de la surface libre. |
| Écoulements souterrains | Physique distincte. |
| Transport de sédiments et évolution du lit | Physique supplémentaire, qui demanderait ses propres preuves. |
| Fond mobile pendant le calcul, dont la création d'une vague par un glissement de terrain | Le fond est fixe pendant un calcul. La vague d'impulsion se calcule à partir d'une vague donnée au départ (F-LOC-006). |
| Qualité et chimie de l'eau | Physique supplémentaire, qui demanderait ses propres preuves. |
| Cavitation, aérodynamique, interaction avancée entre fluide et structure | Hors du domaine initial : eau liquide, incompressible, à surface libre. |
| Pilotage en temps réel, décisions de sûreté, qualification réglementaire | Le produit sert des études hors ligne et n'est pas validé pour ces usages. |
| Résultats estimés par un modèle de langage | Constante 2. |
| Dépendance à un moteur hydraulique tiers pour calculer | Constante 5. Les codes tiers servent seulement de référence de comparaison. |
| Parité de fonctions avec un logiciel historique | L'objectif est un parcours complet et prouvé, pas une liste de modules. |

## 6. Questions ouvertes

Aucune de ces questions ne bloque le travail : chacune a une valeur par défaut avec laquelle les agents avancent, ou sera tranchée par un essai. Tant qu'une question est ouverte, les lignes concernées décrivent la fonction, pas la solution. Les décisions qui engagent la société vers l'extérieur (Q11) reviennent au porteur.

| N° | Question | Lignes concernées | Quand |
|---|---|---|---|
| Q1 | Revue des maquettes du studio par des agents, et ajustement des lignes `prévu` qui en découle. | Lignes `prévu` du studio | Porte R0 |
| Q2 | Orientation du premier démonstrateur. Par défaut : onde de rupture à l'aval d'un ouvrage ; repli : crue fluviale. | F-PRJ-003, F-PRJ-005 | Porte R0 |
| Q3 | Site du premier démonstrateur et hypothèse de bathymétrie retenue. | F-PRJ-003, F-PRJ-006 | Porte R0 |
| Q4 | Moteur de rendu, cadre d'interface et bibliothèque de courbes, tranchés par essais. | F-STU-002 à F-STU-010 | Porte R0 |
| Q5 | Format des champs calculés, tranché par essai. | F-CMP-004, F-API-003 | Porte R0 |
| Q6 | Ordre des phases après D2. Décidé le 29 décembre 2026 : D5 (carte graphique) avant D3 (1D), puis D6, D4a et D4b. La place du zoom local (F-2D-006) dans D3 reste à fixer. | Domaines 4.3 à 4.5 et 4.12 | Révisable à chaque entrée de phase |
| Q7 | Maillage après D1. Par défaut : grille uniforme, jusqu'à mesure contraire. | F-2D-006 | Rouvert par un essai si le démonstrateur se révèle infaisable |
| Q8 | Accélération par carte graphique : bibliothèque et précision, sur essai borné. Un premier essai dès R0 permettrait de remplacer les cibles estimées de CAP-1 par des mesures. | F-EXE-009 | R0 pour l'essai, entrée de D5 pour le choix |
| Q9 | Essai sur un cluster réel. Par défaut : preuve sur un ordonnanceur local, cluster réel sur décision du porteur. | F-EXE-007 | Sans échéance |
| Q10 | Systèmes pris en charge par l'application de bureau et signature des installateurs. | F-DIS-003, F-DIS-004 | Avant D6 |
| Q11 | Licence, dépôt public ou privé, nom public du produit. | Tout le produit | Avant toute démonstration externe |
| Q12 | Modèle unique à précision adaptable : faisabilité, famille mathématique, et ce qu'il changerait à l'ordre des phases. | F-ADP-001, domaines 4.2 à 4.4, CAP-6 | Porte R0, d'après l'étude du fil science |
| Q13 | Vagues : moyen retenu pour les vagues courtes et pour les vagues qui déferlent, cas de validation de chacune, et place du fond mobile si la création d'une vague d'impulsion doit un jour être calculée. | F-2D-008, F-LOC-006 à F-LOC-008 | Porte R0 pour les vagues longues ; entrée de D4a et de D4b pour les autres |

## 7. Règles de tenue

Ces règles valent pour tous les agents et sont reprises dans `AGENTS.md`.

1. **Lire avant d'agir.** Tout agent lit ce document avant de commencer une tâche.
2. **Ce qui n'est pas ici ne se développe pas.** Si une tâche demande une fonctionnalité absente, l'agent s'arrête et propose d'abord une ligne `à l'étude`, en une phrase. Il ne la développe pas.
3. **Seules les lignes `prévu` et `en cours` se développent.** Une ligne `à l'étude` n'autorise que de l'instruction : note, essai borné, maquette.
4. **Chaque changement de code déclare ce qu'il sert.** Sa description cite l'identifiant de la fonctionnalité servie, ou le mot « technique ». L'agent qui relit le changement le vérifie.
5. **Le statut change avec la livraison.** Le passage à `en cours` ou à `livré` se fait dans le même changement que le code, jamais après coup.
6. **`livré` exige une preuve.** La colonne Preuve cite alors un test ou un rapport de validation qui existe et qui passe. Sans preuve, la ligne reste `en cours`.
7. **Qui change un statut.** Le passage à `prévu` se fait à une porte de phase, pour les seules capacités inscrites au plan de la phase. Une idée nouvelle d'un agent reste `à l'étude`. Seul le porteur fait entrer en `prévu` une capacité absente du plan, ou écarte une ligne ; il peut changer n'importe quel statut à tout moment.
8. **`prévu` reste court.** Il est réservé au périmètre engagé : aujourd'hui jusqu'à D2, ensuite la phase en cours et la suivante. Au-delà, une ligne `à l'étude` par capacité, sans détail.
9. **Un identifiant est définitif.** Il n'est ni renuméroté ni réutilisé. Une ligne refusée reste dans le catalogue avec le statut `écarté`.
10. **Une ligne par fonctionnalité, écrite pour l'utilisateur.** Pas de nom de technologie tant que le choix est ouvert, pas de mode d'emploi, pas d'équation, pas de chiffre de résultat. Les cibles chiffrées vivent dans la section 1.5 et nulle part ailleurs. Si un domaine déborde, son détail part dans `docs/product/<domaine>.md` et ce document garde la ligne et le lien.
11. **Aucun nom de personne, de client ou de prospect** n'apparaît dans ce document.
12. **Un contrôle automatique vérifie ce document** à chaque changement : identifiants bien formés et uniques, statut dans le vocabulaire, phase dans la liste, preuve présente et lien valide pour chaque ligne `livré`, et tout identifiant cité ailleurs dans le dépôt existe ici.
