# Maquettes du studio

[Ouvrir la structure des neuf écrans](index.html) dans un navigateur local avec JavaScript activé.
Aucun serveur, téléchargement ni calcul. Choisir un écran dans le plan de gauche, puis un
état à examiner. Les actions relient les étapes et ne modifient aucun fichier d’étude.

Cette première structure illustre les [parcours](../journeys.md) et les
[principes d’interface](../principles.md) sur une étude fictive. Les emplacements des
cartes, courbes et diagnostics décrivent ce que le studio devra afficher. Aucun résultat
n’est fourni. Le choix de la direction visuelle reste ouvert. Le détail des écrans,
la confrontation au champ réel et les revues sont décrits dans le
[plan produit](../../plans/r0-produit.md).

Chaque page porte dans son en-tête deux balises `meta` que vérifie
[`scripts/check_docs.py`](../../../scripts/check_docs.py).

- `hydroflow:lignes` cite les identifiants du [catalogue](../../PRODUCT.md), séparés par des espaces.
- `hydroflow:parcours` cite les étapes, par exemple `P1 étape 5, P2 étape 9`.

Une ligne à l’étude peut avoir une maquette. Elle conserve son statut.
