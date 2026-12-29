# Qualification de TELEMAC-2D 9.1.2

**Les trois niveaux passent.** L’exécutable reproduit les fichiers de ses auteurs dans les
[tolérances fixées avant les calculs](../../../../../references/oracle/telemac/TOLERANCES-AVANT-EXECUTION.md).
Même maillage, même numérotation des nœuds, même connectivité, même instant final.
Le maximum de l’écart absolu est comparé à la fraction annoncée du maximum absolu de la référence.
Les vitesses sont en m/s, les hauteurs en mètres. V est publié pour information.

| Essai | Nœuds | Instant (s) | Écart H / limite | Écart U / limite | Durée du calcul (s) |
|---|---:|---:|---:|---:|---:|
| [Ritter HLLC](N1.json) | 3 200 | 2,5 | 0 / 0,0000951 | 0 / 0,000416 | 14,103 |
| [Ritter NERD](N2.json) | 3 200 | 2,5 | 0 / 0,0000982 | 0 / 0,000529 | 13,304 |
| [Malpasset HLLC](N3.json) | 13 541 | 4 000 | 0,000000477 / 0,0215 | 0,000000477 / 0,00700 | 619,866 |

Le témoin N1 décalé de dix tolérances échoue sur chacun des trois champs. Lors du premier
essai N3, le calcul était terminé mais son rapport n’avait pas été sauvegardé. Le premier
analyseur demandait aussi une colonne de temps d’arrivée nommée différemment dans le fichier.
Le rejeu enregistre le verdict sur H et U sans dépendre de cette colonne.

**Limites.** Sur les mêmes nœuds que les solutions analytiques de Ritter fournies, les erreurs
absolues moyennes non pondérées en hauteur sont de 0,00669 m (HLLC) et 0,01177 m (NERD).
Reproduire un résultat numérique de référence laisse donc une erreur physique ou numérique.
Ce ne sont pas les moyennes par cellule d’HydroFlow. Ne pas en déduire un seuil pour
la grille du corpus. Pour Malpasset, on ne compare ici ni les sondes ni les laisses historiques.
Les trois niveaux qualifient le comparateur dans ce périmètre, pas le moteur d’HydroFlow.

## Rejeu et témoins

```sh
for level in N1 N2 N3
do
    validation/references/oracle/telemac/run.sh "$level" || exit 1
done
sha256sum -c validation/reports/gates/r0/code-tiers/telemac/SHA256SUMS
scripts/tests/docker.sh
scripts/tests/docker_phase.sh
```

Le lancement exige l’identifiant exact de l’image locale. Chaque exécution écrit dans un nouveau
dossier sous `.work/`, sans accès réseau. Le [Dockerfile](../../../../../references/oracle/telemac/Dockerfile)
fige la base et la révision du code mais une reconstruction peut changer les paquets système.
Une autre image exige sa propre qualification. Le contrôle des empreintes porte sur les pièces
archivées. Les durées et les empreintes des fichiers binaires peuvent varier au rejeu.

Les deux témoins ont conservé le conteneur étranger en fonctionnement et retiré le conteneur
étiqueté. Celui de phase utilise un dépôt jetable et filtre le périmètre Docker sur les deux
identifiants du test. Aucun nettoyage global de la machine partagée n’a été exécuté.
