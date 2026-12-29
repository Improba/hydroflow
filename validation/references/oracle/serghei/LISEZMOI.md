# Image figée de SERGHEI-SWE (code tiers exécuté, lot R-B3)

Définition de l'image et scripts écrits par le projet pour exécuter SERGHEI-SWE (licence BSD 3 clauses) dans un conteneur sans réseau. Aucun fichier du code tiers n'est ici : les sources sont récupérées pendant la construction, à un commit figé.

| Fichier | Rôle |
|---|---|
| `Dockerfile` | Image `hydroflow-oracle-serghei:2.1.0` : base Debian 12 épinglée par empreinte, SERGHEI à l'étiquette `v2.1.0`, cas d'essai des auteurs à un commit figé |
| `Dockerfile.v1.0` | Image `hydroflow-oracle-serghei:1.0` : version de l'article, depuis l'archive Zenodo vérifiée par sa somme |
| `lancer.sh`, `lancer-v1.0.sh` | Lancent un calcul dans le conteneur, sans réseau, avec les étiquettes du projet ; le dossier de travail est donné par `SERGHEI_WORKDIR` |
| `generer.py` | Écrit les entrées des ruptures de barrage d'après les paramètres publiés |
| `erreurs.py` | Calcule les écarts et écrit le fichier de qualification |
| `sensibilites.sh` | Variantes informatives (nombre de CFL, seuil sec, bords) |

État : **non qualifié** (voir la [décision 0011](../../../../docs/architecture/adr/0011-code-tiers-oracle.md) et le rapport sous `validation/reports/gates/r0/code-tiers/serghei/`). Les sorties de ce code ne servent donc pas de référence ; elles restent un recoupement informatif.

L'agent qui écrit le moteur ne lit ni ce code tiers ni ses sorties détaillées.
