# 0002. Limite de longueur des fichiers

**Statut** Acceptée

## Contexte

Des fichiers courts aident à comprendre la responsabilité de chaque partie du code et
à relire les changements.

## Décision

- Compter les lignes physiques, y compris les commentaires et les lignes vides.
- Limiter les fichiers de code, de test et de script à 500 lignes. Le contrôle avertit
  à 400 lignes et échoue au-delà de 500.
- Pour les documents, 500 lignes est un repère qui donne lieu à un avertissement.
  Les fichiers `README.md` et `AGENTS.md` de la racine ont un plafond de 150 lignes.
- Utiliser [`.linelimit-allow`](../../../.linelimit-allow) pour les exceptions motivées, selon le format indiqué dans
  le fichier. Reporter les nouvelles exceptions à la clôture de la phase. La règle
  s’applique dès le premier commit, sans liste d’antériorité.

Découper le code par responsabilité. Réserver les fichiers de module aux déclarations.
Mettre les tests unitaires dans un fichier voisin, les tests d'intégration par comportement
et les aides communes dans un module dédié. Séparer chaque étape du solveur et ranger les
tables de coefficients dans les données. Prévoir un fichier par ressource de l'API.
Pour l'interface, assembler chaque page à partir de composants.

Le [contrôle de longueur](../../../scripts/check_lines.sh)
s’exécute en local et dans les [contrôles automatiques](../../testing.md).

Voir la [décision T8](../../plans/decisions.md).
