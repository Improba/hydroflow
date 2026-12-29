# Pose des seuils par programme

`apply_thresholds.py` écrit les seuils `order1` des quatorze contrôles de la CI (`a01` à `a12`) à partir du fichier JSON de l'oracle du contradicteur. Aucun seuil n'est écrit à la main.

```
python3 validation/references/thresholds/apply_thresholds.py <oracle-seuils.json> --dry-run
python3 validation/references/thresholds/apply_thresholds.py <oracle-seuils.json> [--ready]
```

Pour chaque cas, l'outil :

1. vérifie que chaque métrique du `case.toml` a une valeur dans le JSON, et inversement ;
2. recalcule le seuil selon la section 4 de la spécification du corpus R-B2, sans lire celui de l'oracle : invariant exact `10 x N_pas x 2,2e-16 x échelle` arrondi à la puissance de dix supérieure (échelle tirée de l'état initial du cas : `H`, `H sqrt(g H)` ou 1 selon l'unité), seuil 0 exact pour `min-depth` et les comptes, `1,5 x oracle` arrondi au-dessus à deux chiffres pour un niveau d'erreur, une maille pour un ressaut, 0,8 pour un ordre sur solution lisse, ordre de l'oracle moins 0,15 sinon ;
3. refuse le cas si son seuil, sa règle ou son sens diffèrent de ceux du JSON : deux calculs indépendants doivent s'accorder ;
4. laisse le cas en `draft`, en disant pourquoi, si l'oracle ne satisfait pas son propre seuil, si l'écart de ressaut de l'oracle dépasse deux tiers de maille, ou si aucune dégradation de la section `degradations` (hors variantes `cfl-*`) ne franchit un seuil d'un cas à niveau d'erreur ;
5. insère les blocs `[[metric.threshold]]` (justification d'une ligne : valeur de l'oracle, règle, fichier JSON et son empreinte SHA-256) et, pour les cas stationnaires, `final_time_s` (`stationnarite.retenue_s`), sans réécrire le reste du fichier.

Si un seul cas est refusé, rien n'est écrit. `--dry-run` affiche le tableau sans écrire. `--ready` ajoute `thresholds` à `covers` et passe à `ready` les cas sans raison de rester en `draft` dont `covers` nomme alors les quatre points ; `reference` et `parameters` restent à la relecture. Après écriture : `xtask check`, puis `xtask lock` pour les cas prêts.

Python standard seulement (3.11 ou plus, pour `tomllib`).
