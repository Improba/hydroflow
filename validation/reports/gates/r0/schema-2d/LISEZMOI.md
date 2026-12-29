# Preuves de la décision « schéma 2D » (porte R0)

Ces fichiers sont les mesures citées par la [décision 0010](../../../../../docs/architecture/adr/0010-schema-2d.md), la [fiche du modèle 2D](../../../../../docs/science/models/shallow-water-2d.md) et les [limites](../../../../../docs/science/limits.md). Ils ont été produits le 29 décembre 2026 par des programmes jetables, hors du dépôt, puis copiés ici. Une preuve de porte ne se réécrit pas.

| Dossier | Contenu | Produit par |
|---|---|---|
| `oracle-1d/` | Oracle 1D écrit d'après les articles : erreurs sur les ruptures de barrage, lame mince, lectures et constats | Contradicteur (Codex, gpt-6.2-sol) |
| `relecture-equations/` | Dérivations du fil science et leur relecture contradictoire, avec la sortie des contrôles par programme et de leurs témoins négatifs | Fil science (Claude Fable), puis contradicteur |
| `depart-reconstruction/` | Dix essais qui départagent trois reconstructions ; les longues séries du fichier de résultats sont résumées par leur longueur et leurs extrêmes | Contradicteur |
| `essais-du-fil-science/` | Positivité en 2D, force de pente, vitesses d'onde au front sec, seconde écriture indépendante des reconstructions, contrôle de la forme en différences, schéma de la fiche 2D exécuté tel quel | Fil science |

Les programmes qui ont produit ces mesures (oracle du contradicteur, écritures du fil science) ne sont pas dans ce dossier : ils rejoignent `validation/references/` avec les seuils du corpus, et l'agent qui écrira le moteur ne les lit pas. Vérification faite par des agents, sans relecteur humain.
