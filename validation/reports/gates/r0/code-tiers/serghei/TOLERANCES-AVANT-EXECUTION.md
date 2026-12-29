# Qualification de SERGHEI-SWE : tolérances écrites avant toute exécution

Écrit par le fil science (Claude Fable) le 2026-12-29T16:21:53Z, avant que le code ait été construit ou exécuté sur cette machine. Ce fichier ne se modifie plus : si une tolérance se révèle mal posée, on l'écrit dans le rapport, on ne la déplace pas.

Choix (décision O7, à confirmer par la qualification) : premier code tiers, SERGHEI-SWE, étiquette v2.1.0 (BSD 3 clauses) ; repli sur l'archive Zenodo de la v1.0 (record 7041423, MD5 a974cc21475fe3eaf89a0e174ffadcf2), qui est la version de l'article. Second code, de famille différente : TELEMAC-2D v9.1.2 (GPL v3, exécuté seulement), instruit après.

Source des valeurs publiées : Caviedes-Voullième et al., Geosci. Model Dev. 16, 977-1008, 2023, tables 2 et 3, relevées par extraction de texte (pas sur une figure). Normes de l'article (équation A3) : somme sur les mailles, sans pondération par la taille de maille.

| Niveau | Cas | Valeur publiée | Tolérance | Motif |
|---|---|---|---|---|
| 1 | Lac au repos avec bosse émergée, 1000 mailles (table 2, ligne « Fig. 4 ») | L1 = L2 = Linf = 0,0 m | Linf sur la cote de surface <= 1e-12 m dans les mailles mouillées ; débit unitaire <= 1e-12 m²/s | L'article écrit 0,0 en double précision ; 1e-12 laisse la place aux arrondis. Témoin d'installation, peu discriminant |
| 2a | Ritter, 1000 mailles (table 3) : hL = 0,005 m, hR = 0, domaine 10 m, barrage à 5 m, 6 s, sans frottement | L1(h) = 0,00396 m | Écart relatif <= 15 % | Le nombre de CFL, les bords et l'instant exact de sortie ne sont pas écrits ; 15 % est très inférieur au rapport 5,8 entre 1000 et 10 000 mailles |
| 2b | Ritter, 1000 puis 10 000 mailles | L1(h) = 0,00068 m à 10 000 mailles ; taux R(h) = 0,76 | Taux observé dans 0,76 ± 0,10 | Idem |

Verdict : le code est « qualifié » si les niveaux 1, 2a et 2b passent. Si 2a ou 2b échoue, le résultat est conservé, le code est « non qualifié » et la mention s'écrit sur les cas concernés.

Témoin négatif exigé : la même chaîne de calcul d'erreur, appliquée à un champ volontairement décalé de 1 mm (niveau 1) ou à une solution exacte dont le barrage est déplacé de 0,5 m (niveau 2), doit échouer.

Remarque préalable, écrite avant exécution : l'oracle du contradicteur (HLL et reconstruction hydrostatique, CFL 0,45) donne pour Ritter à 800 mailles une erreur L1 pondérée de 1,168e-4 m², soit environ 0,0093 m en somme non pondérée. C'est 2,4 fois la valeur publiée par SERGHEI à 1000 mailles. L'écart peut venir du flux (Roe augmenté contre HLL), du nombre de CFL ou de la définition de l'erreur : la qualification doit l'éclairer, sans que cette remarque change les tolérances ci-dessus.
