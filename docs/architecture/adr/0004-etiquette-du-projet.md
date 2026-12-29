# 0004. Étiquette du projet

**Statut** Acceptée

Tout objet créé hors de Git porte la marque du projet. La racine temporaire est
`.work/` dans le clone principal, déterminé par le dossier Git commun.

- Utiliser `worktrees/<id>/` pour la branche `lot/<id>` ou `feat/lot/<id>` et
  `lots/<id>/` pour les fichiers jetables, sous cette racine. Identifiant alphanumérique
  avec traits courts ou soulignés. Conserver toute branche dont la fusion reste incertaine.
- Lancer les processus avec `HYDROFLOW_LOT=<id>`. Enregistrer dans `pids/<id>/<pid>`
  le champ 22 de `/proc/<pid>/stat` au lancement. Vérifier propriétaire, identité et
  étiquette avant de demander l'arrêt par descripteur Linux.
- Réserver `build/<id>/` aux compilations et `expired/<id>/` aux traces et rapports
  périmés. Garder les preuves, caches partagés et travaux en cours hors de ces dossiers.
- Pour un prototype jetable, passer `phase --prototype <sujet>`. Seul
  `conception/essais/<sujet>/`, voisin du clone principal, ignoré par Git et marqué
  par un fichier `.hydroflow` contenant `project=hydroflow`, est admissible.
- Étiqueter les objets Docker par `project=hydroflow`, les conteneurs aussi par
  `lot=<id>`. Préfixer les projets Compose par `hydroflow-`.
- Réserver le constructeur local `hydroflow-builder` (pilote `docker-container`,
  nœud `hydroflow-builder0`). Précréer le volume local sans options
  `buildx_buildkit_hydroflow-builder0_state` avec les étiquettes `project=hydroflow`
  et `builder=hydroflow-builder`. Le cache ne se vide que dans ce constructeur
  actif, après vérification du volume dédié. Aucun nettoyage global.

Voir les [commandes et témoins](../../testing.md#nettoyage).
