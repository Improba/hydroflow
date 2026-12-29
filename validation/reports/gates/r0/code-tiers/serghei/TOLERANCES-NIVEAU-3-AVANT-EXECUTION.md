# Qualification de SERGHEI-SWE, niveau 3 : tolérance écrite avant exécution

Écrit par le fil science (Claude Fable) le 2026-12-29T16:42:26Z, après l'échec du niveau 2 et avant toute exécution du cas ci-dessous. Le niveau 2 reste un échec conservé : ses tolérances ne sont pas modifiées et le rapport le dit.

Constat qui motive ce niveau : la valeur calculée pour Ritter à 1000 mailles (0,0101 m en somme non pondérée) est 2,6 fois la valeur publiée dans la table 3 de l'article, mais elle est à quelques pour cent de celle de l'oracle du contradicteur, écrit indépendamment d'après les articles (0,0093 m à 800 mailles). L'écart vient donc probablement de la définition de la valeur publiée, que l'article ne permet pas d'établir. Une table d'article n'était pas le bon objet de qualification ; un fichier de résultat publié par les auteurs en est un meilleur.

| Niveau | Cas | Référence publiée par les auteurs | Tolérance | Motif |
|---|---|---|---|---|
| 3a | `Analytical/dambreakX_4_1` du dépôt `serghei_testcases`, commit 3e009188, entrées inchangées | Sortie de référence du même dossier (`unitTest/output.nc`) | Sur la hauteur d'eau au dernier instant commun : max abs(h - h_ref) <= 1e-6 x max(h_ref) ; même critère sur le débit si le fichier le porte | Mêmes entrées, même schéma ; seuls la version du code (2.1.0 contre celle de la référence), le compilateur et l'ordre des opérations changent. Un changement de schéma entre versions ferait échouer : ce serait alors un constat, pas une raison de relâcher |
| 3b | Un second cas du même dépôt qui porte une sortie de référence, choisi par ordre alphabétique des dossiers de `Analytical/` hors `dambreakX_4_1` | Sa sortie de référence | Même critère | Éviter qu'un seul cas passe par hasard |

Verdict du niveau 3 : « qualifié sur fichiers de référence des auteurs » si 3a et 3b passent. Le libellé complet du code devient alors : « niveau 1 réussi, niveau 2 (table de l'article) échoué et conservé, niveau 3 (fichiers de référence) réussi ». Si le niveau 3 échoue, le code reste « non qualifié » et le repli du plan s'applique.

Témoin négatif : le champ calculé, décalé de 1e-5 x max(h_ref), doit échouer.
