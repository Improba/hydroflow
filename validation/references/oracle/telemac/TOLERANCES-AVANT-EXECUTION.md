# Qualification de TELEMAC-2D : tolérances écrites avant toute exécution

Écrit par le fil science (Claude Fable) le 2026-12-29T16:43:13Z, avant que le code ait été construit ou exécuté sur cette machine. Ce fichier ne se modifie plus.

Rôle : second code tiers, d'une famille numérique différente (éléments finis et volumes finis sur triangles), exécuté seulement. Licence GPL v3 : aucun fichier du code ni de ses exemples n'entre dans le dépôt HydroFlow ; seuls des résultats chiffrés et la définition de l'image en sortent. Version : étiquette v9.1.2 du dépôt officiel, figée par son identifiant de commit.

| Niveau | Cas, entrées inchangées | Référence publiée par les auteurs | Tolérance | Motif |
|---|---|---|---|---|
| 1 | `examples/telemac2d/dambreak/t2d_ritter-hllc.cas` | `f2d_ritter-hllc.slf` du même dossier | Au dernier instant commun : max abs(H - H_ref) <= 1e-4 x max(H_ref), et max abs(U - U_ref) <= 1e-4 x max(abs(U_ref)) | Même version, même maillage, même schéma explicite : seuls le compilateur et l'ordre des opérations changent |
| 2 | `t2d_ritter-nerd.cas` (éléments finis) du même dossier, ou le premier cas en éléments finis du dossier par ordre alphabétique si ce nom n'existe pas | Son fichier `f2d_*.slf` | Même critère | Qualifier aussi la branche éléments finis |
| 3 | `examples/telemac2d/malpasset`, cas en volumes finis HLLC | Son fichier `f2d_malpasset-hllc.slf` | Même critère, à 1e-3 | Cas réel, calcul long, sec et mouillé : un seuil dix fois plus large tolère des bascules de mailles au front |

Verdict : « qualifié » si les niveaux 1 et 2 passent ; le niveau 3 décide seulement si le code peut servir de référence pour Malpasset. Témoin négatif : champ décalé de dix fois la tolérance, qui doit échouer. Un échec est conservé tel quel.
