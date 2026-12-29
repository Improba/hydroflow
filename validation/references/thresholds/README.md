# Vérifier les propositions de seuils

`apply_thresholds.py` contrôle les propositions de seuils d'ordre 1 des cas A1 à A12 à partir du JSON de l'oracle. Le tableau est un diagnostic avant la relecture du contradicteur. Le fichier d'entrée est identifié par son empreinte.

```sh
python3 validation/references/thresholds/apply_thresholds.py <oracle-seuils.json>
```

Le programme recalcule les propositions à partir des cas et des mesures. Il vérifie la correspondance des métriques, le sens et l'origine du seuil, l'instant proposé pour les cas stationnaires et, pour A12, l'ordre minimal sur tous les couples de grilles voisines. Pour un niveau d'erreur, il signale qu'une comparaison au code tiers à maillage égal reste requise. Il contrôle aussi qu'au moins une dégradation volontaire franchit un seuil du cas.

Les propositions du seul oracle ne suffisent pas à figer les seuils. Une métrique d'invariant mêlée à un cas de niveau d'erreur garde son origine flottante et demande une décision sur la définition du cas. Les simulations servant de preuve doivent utiliser les paramètres du cas, y compris les conditions de bord. Pour poser les seuils et passer un cas à `ready`, appliquer le [protocole](../../../docs/science/protocol.md), puis conserver les preuves et l'accord écrit. L'outil travaille en lecture seule.

Python 3.11 ou plus.
