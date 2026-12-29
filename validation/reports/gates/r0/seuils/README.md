# Seuils du corpus, deuxième calcul et contrôle ciblé

**Accord refusé, aucun seuil écrit.** Le [rapport du contradicteur](CHALLENGE-SEUILS-2.md)
décrit la campagne initiale. Conserver ses échecs. Les quatorze cas comprennent trois
variantes A07. Les essais locaux s’y ajoutent. Les durées estimées concernent le prototype.

Depuis la racine du dépôt, la commande suivante reproduit [l’audit](audit-seuils2.txt).
Le code de sortie non nul signale le refus. Le vérificateur ne modifie aucun cas.

```sh
python3 validation/references/thresholds/apply_thresholds.py \
    validation/reports/gates/r0/seuils/resultats/oracle-seuils-2.json
```

- **A12.** Le minimum des pentes successives vaut 0,880425, contre 0,932351 sur le seul dernier
  couple. Le dernier couple ne suffit pas. La comparaison refuse la valeur publiée.
- **A09.** La condition de face initiale perd la force de pente dans la première maille.
  Le [contrôle ciblé](contre-essai.json) reproduit 0,00457391 d’erreur relative avant correction
  et 1,78 × 10⁻¹⁵ après 100 pas avec le terme de bord de la fiche 2D. Le débit et le niveau
  sont imposés en régime fluvial. Vérifier ce régime dans la maille et sur la face.
- **L04.** Les six hauteurs négatives venaient d’un essai à faces imposées avec
  r = h/(S Δx), des débits initialement non nuls et 100 pas. Le [cas défini](../../../../cases/l04-pente-uniforme-rapports/case.toml)
  utilise r = S Δx/h, deux bords périodiques, un départ au repos et 100 s.
  Les huit rapports du cas exécutés sur chaque axe donnent au plus 6,17 × 10⁻¹³ d’écart relatif.
  Ne pas transférer un seuil entre ces expériences.

Pour répéter le contrôle ciblé, charger les paramètres des deux fichiers TOML dont les empreintes
figurent dans le résultat. Utiliser l’oracle 2D du contradicteur sur une bande de quatre rangées
avec murs latéraux, dans les deux orientations. Pour A09, rejouer sans puis avec la correction
de pression de pente aux deux faces. Pour L04, recopier les états opposés dans les fantômes,
prolonger le plan en altitude et boucler les pentes. Comparer les moyennes par rangée
à la vitesse normale de Manning. Conserver le minimum de profondeur et la dérive de volume.

Une vérification ciblée de deux cas ne vaut pas accord sur le corpus. Il reste à faire
coïncider les conditions aux limites, départager les sept seuils individuels peu discriminants,
refaire les comparaisons au même maillage et obtenir la relecture écrite.
Second fournisseur : non disponible sur la reprise.
