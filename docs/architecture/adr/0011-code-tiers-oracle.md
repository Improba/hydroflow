# 0011. Code tiers servant d'oracle

**Statut** Proposée (point ouvert O7, à trancher à la porte R0). Numéro provisoire, à recaler à la fusion.

## Contexte

Le plan de la phase R0 demande un code ouvert reconnu, exécuté en local dans une image figée et jamais lu par l'agent du moteur, pour fournir des niveaux d'erreur de référence. Avant de servir, ce code doit reproduire un cas publié par ses propres auteurs, sous une tolérance écrite avant l'exécution. Neuf candidats ont été instruits (`validation/reports/gates/r0/code-tiers/instruction-candidats.md`).

## Décision

- Premier candidat, SERGHEI-SWE (BSD 3 clauses, même famille de schéma, flux différent) : **non qualifié**. Il reste exécutable comme recoupement informatif ; ses sorties ne fondent aucun seuil.
- Second candidat, TELEMAC-2D v9.1.2 (GPL v3, exécuté seulement, famille différente) : qualification en cours contre les fichiers de résultat de référence de ses auteurs, tolérances écrites avant exécution. Aucun fichier de ce code ni de ses exemples n'entre dans le dépôt.
- Tant qu'aucun code n'est qualifié, le repli du plan s'applique : les niveaux d'erreur reposent sur l'oracle du contradicteur (`projet2026oracle` dans la [bibliographie](../../science/bibliography.md)), et les cas concernés portent la mention « code tiers : non qualifié ».

## Ce qui a été observé pour SERGHEI

Rapport : `validation/reports/gates/r0/code-tiers/serghei/RAPPORT-QUALIFICATION.md`. Image et scripts : `validation/references/oracle/serghei/`.

- Le code se construit et s'exécute sans réseau ; les versions 2.1.0 et 1.0 (celle de l'article) donnent des résultats identiques bit à bit sur les mêmes entrées.
- Niveau 1, lac au repos avec bosse émergée : réussi (écarts nuls, tolérance 1e-12).
- Niveau 2, table de l'article de ses auteurs (`caviedes2023serghei`, rupture sur fond sec à 1000 mailles) : échoué. Erreur obtenue 0,0101 m contre 0,00396 m publié (écart de 156 %, tolérance 15 %) ; taux de convergence 0,63 contre 0,76 ± 0,10.
- Niveau 3, fichiers de résultat de référence fournis par les auteurs avec leurs cas d'essai : échoué (écart maximal 1,4e-2 m, tolérance 4e-6 m).
- Les témoins négatifs échouent comme ils le doivent. Aucune tolérance n'a été modifiée après coup ; le niveau 3 a été écrit après l'échec du niveau 2 et avant toute exécution de son cas.
- Recoupement informatif : sur la rupture sur fond sec, l'erreur de ce code à 1000 mailles vaut 0,87 fois celle de l'oracle du contradicteur à 800 mailles, soit à 1 % près ce que donne la différence de maillage ; sur fond mouillé, 0,79 fois. Deux familles de flux écrites séparément donnent donc des erreurs voisines. Ce recoupement ne remplace pas la qualification.

L'écart à la table publiée n'est pas expliqué : la définition de la norme de l'article ne permet pas de retrouver ses valeurs à partir de nos sorties, et les fichiers de référence ne disent pas quelle version les a produits. Ce n'est pas un jugement sur la justesse du code.

## Conséquences

Échec conservé dans les [limites](../../science/limits.md), section 4. Si TELEMAC-2D se qualifie, il devient la référence exécutée pour les ruptures de barrage, Thacker et Malpasset, et une seconde décision le dit. Sinon, la mention « code tiers : non qualifié » reste sur les cas, et la recherche d'un code tiers reprend à l'entrée de D1 sans bloquer.

Accord du contradicteur : à demander sur ce texte.
