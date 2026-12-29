# Documentation

## Choisir par où commencer

| Lecteur | Où commencer |
|---|---|
| Curieux | [La présentation du projet](../README.md) et [le produit en une page](PRODUCT.md#1-le-produit-en-une-page) |
| Ingénieur | [Le parcours d’une étude](PRODUCT.md#13-le-parcours-principal) et [les profils d’utilisateurs](design/personas.md) |
| Concepteur | [Principes](design/principles.md), [parcours](design/journeys.md) et [maquettes](design/mockups/README.md) |
| Scientifique | [Les règles de vérification](testing.md) et [les constantes du produit](PRODUCT.md#2-constantes-produit) |
| Développeur | [Les règles de contribution](../AGENTS.md), [les conventions](plans/conventions.md) et [les décisions d’architecture](#décisions-darchitecture) |
| Évaluateur | [La feuille de route](plans/README.md), [l’avancement](plans/etat.md) et [les règles de vérification](testing.md) |

## Où vit chaque information ?

Chaque information a un seul emplacement de référence. Les autres documents y renvoient.

| Information | Emplacement de référence |
|---|---|
| Pourquoi le projet existe et à qui il s’adresse | [README.md](../README.md) |
| Comment contribuer | [AGENTS.md](../AGENTS.md) |
| Fonctionnalités, statuts, périmètre et questions ouvertes du produit | [PRODUCT.md](PRODUCT.md) |
| Ordre des phases et détail des lots | [Feuille de route et plans de phase](plans/README.md) |
| Conditions de passage entre les phases, rôles, structure des lots et nettoyage | [Conventions](plans/conventions.md) |
| Décisions prises, valeurs par défaut et décisions réservées | [Registre des décisions](plans/decisions.md) |
| Lancement et reprise | [Lancement](plans/lancement.md) |
| Avancement de chaque lot | [État des lots](plans/etat.md) |
| Contrôles, commandes, budgets et protocoles de vérification | [Vérifications](testing.md) |
| Choix d’architecture en vigueur | [Décisions d’architecture](#décisions-darchitecture) |
| Guides, fiches de modèle, contrats et conception de l’interface | `docs/` |
| Modèles, hypothèses, schéma et domaine de validité | Fiches [du modèle 2D](science/models/shallow-water-2d.md) et [du modèle 1D](science/models/saint-venant-1d.md), [modèles locaux](science/local-models.md) |
| Ce que les modèles ne savent pas faire, et les échecs conservés | [Limites connues](science/limits.md) |
| Comment une preuve se construit, se fige et se change | [Protocole de validation](science/protocol.md) et [matrice générée](science/validation.md) |
| Dans quels cas faut-il enrichir la physique des vagues ? | [Précision adaptable et limites des modèles](science/precision-adaptable.md) |
| Sources scientifiques et statut de chaque affirmation | [Bibliographie](science/bibliography.md) et [état de l’art des couplages](science/couplages-etat-de-l-art.md) |
| Cas, missions d’usage, références et rapports de validation | `validation/` |
| Sources de données, droits et récupération | [Sources](data/sources.md), [Malpasset](data/malpasset.md), [cas réels mesurés](data/cas-reels.md) et [comparaison des sites candidats et essais du Reyran](data/sites.md) |
| Manifestes et petits jeux d’essai | `data/` |

La [référence du produit](PRODUCT.md) prévaut sur les décisions d’architecture, qui
prévalent sur le plan de la phase. Les conventions font foi pour les règles communes
que résume la feuille de route.

## Décisions d’architecture

- [0001. Langue](architecture/adr/0001-langue.md)
- [0002. Limite de longueur](architecture/adr/0002-limite-de-longueur.md)
- [0003. Nommage technique](architecture/adr/0003-nommage-technique.md)
- [0004. Étiquette du projet](architecture/adr/0004-etiquette-du-projet.md)
- [Budgets de CI](architecture/adr/budgets-ci.md)
- [Fil vertical du Reyran](architecture/adr/fil-vertical.md) et [premier affichage](../validation/reports/gates/r0/affichage/README.md)
- [Calcul graphique](architecture/adr/calcul-gpu.md) (piste de recherche)
- [Cadre d’interface](architecture/adr/cadre-interface.md) (proposé)
- [Réemploi de GazFlow](architecture/reuse.md) (inventaire)
- [Lecture des rasters](architecture/adr/lecture-rasters.md) (proposée)
- [Format des champs](architecture/adr/format-champs.md) (proposée)
- [Chaîne de contrats](architecture/adr/chaine-contrats.md) (proposée)
- [0010. Schéma numérique du modèle 2D](architecture/adr/0010-schema-2d.md) (proposée)
- [0011. Code tiers servant d’oracle](architecture/adr/0011-code-tiers-oracle.md) (proposée)

## Tenir la documentation

- Relier chaque document Markdown de `docs/` et la page d’entrée des maquettes à cet index, directement ou par un chemin de liens.
  Le contrôle du dépôt vérifie l’accès aux fichiers depuis l’index.
- Appliquer [la décision sur la langue](architecture/adr/0001-langue.md) et
  [les limites de longueur](architecture/adr/0002-limite-de-longueur.md).
- Tenir un plan par phase et appliquer [les règles de tenue et d’archivage des plans](plans/conventions.md).
- Mettre à jour la fiche existante au fil du travail. Choisir les noms d’après le sujet
  et garder l’historique dans git.
- Placer les preuves exécutables et leurs rapports dans `validation/`. Pour un chiffre
  de résultat, citer le rapport de validation qui en est la référence.
- Indiquer dans chaque fiche de modèle qui l’a vérifiée, avec quel modèle, quand et sur quoi.
- Livrer la documentation de chaque phase avec le reste du travail, selon son plan.

## Rédiger le README de la racine

Viser 150 lignes au plus. Définir les termes techniques à leur première occurrence ou
employer des mots courants. Présenter les usages et les principes. Pour le détail des
fonctions et de leur état, renvoyer à la référence du produit. Garder les chiffres qui
changent avec les versions dans leurs rapports.

1. Titre et promesse en une phrase simple. Prévoir une image légendée dans la version complète.
2. À quoi ça sert ? Poser trois ou quatre questions accessibles et donner le résultat attendu.
3. Comment ça marche ? Décrire les données, les lois suivies par le calcul et les niveaux
   de détail, avec une comparaison facile à visualiser.
4. Peut-on faire confiance aux résultats ? Dire en cinq lignes ce que les programmes et
   les agents vérifient, et nommer les limites d’usage.
5. Essayer. Prévoir trois commandes d’installation au plus et une première étude en cinq
   étapes. Tant que le dépôt se met en place, dire qu’il n’y a rien à installer.
6. Où en est le projet ? Donner une ligne d’état et un seul lien vers [PRODUCT.md](PRODUCT.md).
7. Aller plus loin. Donner une entrée par lecteur.
8. Licence et contact. À ce stade, indiquer qu’aucune licence d’utilisation n’est accordée.

Le [protocole de lecture et les critères de vérification](testing.md) décrivent comment
évaluer la compréhension du README en session neuve.

## Arborescence cible

```text
README.md                       Présentation du projet
AGENTS.md                       Règles de contribution
docs/
  README.md                     Index par lecteur
  PRODUCT.md                    Référence du produit
  plans/
    README.md                   Feuille de route
    <phase>.md                  Plan de phase
    archive/                    Plans clos
  guides/                       Prise en main, commandes et exemples
  design/                       Principes d’interface, parcours et maquettes
  science/
    models/                     Fiches de modèle
    limits.md                   Domaine de validité et échecs conservés
    protocol.md                 Types de preuves, seuils et profils
    validation.md               Matrice générée à partir des cas
  data/sources.md               Sources, licences, empreintes et récupération
  architecture/
    overview.md                 Unités de code, dépendances et flux
    adr/NNNN-titre.md            Décisions avec statut, 30 lignes au plus
  contracts/                    Schéma d’étude, OpenAPI et outils MCP
  testing.md                    Niveaux de vérification, commandes et budgets
validation/
  cases/                        Cas de validation
  usage/                        Profils et missions d’usage
  references/                   Références de validation
  reports/                      Rapports de validation
data/                           Manifestes et petits jeux d’essai, cache ignoré par git
```
