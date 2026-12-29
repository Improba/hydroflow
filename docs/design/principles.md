# Principes d'interface

> État au 29 décembre 2026. Dix principes qui règlent ce que montre chaque écran du studio. Ils servent aux maquettes, à leur revue et, en D2, à la revue de conformité des écrans.
> Chaque principe découle d'une constante ou d'une ligne de [PRODUCT.md](../PRODUCT.md), d'un persona de [personas.md](personas.md) ou du cap (PRODUCT.md, section 1.5). Aucun ne crée de fonctionnalité : en cas d'écart, PRODUCT.md fait foi.
> Les parcours qui les mettent à l'épreuve sont dans [journeys.md](journeys.md).

| N° | Principe |
|---|---|
| 1 | L'outil ne décide pas à la place de l'ingénieur |
| 2 | Un résultat ne se montre jamais sans ses limites |
| 3 | Les chiffres viennent du calcul |
| 4 | Chaque donnée dit d'où elle vient |
| 5 | Ce qui change se voit |
| 6 | Le même travail sur toutes les surfaces |
| 7 | Pas de rendu plus fin que le calcul |
| 8 | Les repères du métier |
| 9 | L'état est toujours lisible |
| 10 | Local d'abord |

## 1. L'outil ne décide pas à la place de l'ingénieur

| | |
|---|---|
| Énoncé | Toute valeur qui pèse sur le résultat est choisie par l'ingénieur, ou affichée comme une valeur par défaut qu'il peut changer |
| D'où il vient | Constante 4 ; F-STU-003, F-2D-003 ; lignes écartées F-PRJ-012 (ajustement automatique) et F-1D-005 (choix automatique du modèle) ; Lucie, Karim |
| Ce qu'il impose | Rien de prérempli sans le dire. Chaque valeur par défaut porte la marque « valeur par défaut », sa justification et sa source, et se modifie sur place. Les réglages avancés sont repliés, jamais cachés : le panneau dit combien il en contient et si l'un d'eux a été modifié. L'aide vient sur demande, avec un aperçu de ce qu'elle changerait, et n'agit qu'après accord. Aucune donnée corrigée et aucune physique changée en silence |
| À faire | « Frottement : valeur par défaut, justifiée pour un lit naturel sans végétation dense. Modifier » |
| À ne pas faire | Un champ déjà rempli sans marque ; un bouton « optimiser » qui change plusieurs paramètres d'un coup ; un réglage dont dépend le résultat rangé dans un menu sans indice |

## 2. Un résultat ne se montre jamais sans ses limites

| | |
|---|---|
| Énoncé | Le domaine de validité, l'état du calcul et la nature de chaque grandeur s'affichent à côté du résultat, pas dans une page à part |
| D'où il vient | Constante 3 ; F-QUA-004, F-QUA-006, F-QUA-007 ; Hélène, Nadia ; règle de priorité de personas.md |
| Ce qu'il impose | Les zones hors du domaine de validité sont marquées sur la carte. Mesuré, calculé et supposé se distinguent par une légende constante. La fiche du modèle et la matrice de validation sont à un clic du résultat. Un résultat partiel, non convergé ou échoué porte sa marque sur la carte, les courbes, la comparaison et l'export, et ne reçoit jamais le rendu d'un résultat valide |
| À faire | Une carte non convergée grisée, sous un bandeau « non convergé », avec le diagnostic en cause ouvert à côté |
| À ne pas faire | La même palette pour un résultat partiel et un résultat complet ; les limites reléguées dans un onglet « à propos » |

## 3. Les chiffres viennent du calcul

| | |
|---|---|
| Énoncé | Chaque chiffre affiché sort du moteur ou d'une donnée d'entrée, et l'écran permet de remonter à son origine |
| D'où il vient | Constante 2 ; PRODUCT.md, section 1.4 ; F-QUA-001, F-MCP-004, F-PRJ-007 ; Thomas, Mathieu |
| Ce qu'il impose | Une valeur lue renvoie au calcul qui l'a produite et aux données qui l'ont nourrie. Une estimation (F-EXE-005) est écrite comme une estimation, jamais comme une mesure. Aucun chiffre n'est produit, arrondi pour faire joli ou complété par un modèle de langage. Une valeur absente s'affiche comme absente |
| À faire | « Hauteur maximale à la sonde, calculée. Origine : calcul de la variante A, dossier de calcul » |
| À ne pas faire | Un texte rédigé par un agent qui cite un chiffre sans référence ; une case vide remplie par une valeur voisine |

## 4. Chaque donnée dit d'où elle vient

| | |
|---|---|
| Énoncé | Une donnée d'entrée se montre avec sa provenance, ses transformations et ses lacunes |
| D'où il vient | Constante 3 ; F-PRJ-004, F-PRJ-006, F-PRJ-007 ; Karim, Nadia |
| Ce qu'il impose | Source, licence, date, empreinte et transformations sont lisibles depuis la donnée. Les lacunes et les zones sans valeur sont dessinées, avec ce que le calcul en fait. Une hypothèse de fond du lit reste signalée sur la carte des résultats, pas seulement à l'import |
| À faire | Une pastille « fond du lit supposé » près de chaque carte de résultat, qui ouvre l'hypothèse |
| À ne pas faire | Combler les zones sans valeur sans le dire ; perdre la mention de l'hypothèse après l'import |

## 5. Ce qui change se voit

| | |
|---|---|
| Énoncé | Aucune modification d'une étude, par l'ingénieur ou par un agent, ne passe inaperçue |
| D'où il vient | Constante 4 ; F-PRJ-009, F-CMP-002, F-MCP-005 ; Thomas, Lucie |
| Ce qu'il impose | Une variante ne touche jamais l'étude d'origine. La comparaison affiche toujours le tableau des hypothèses qui diffèrent, même quand il n'en contient qu'une. Ce qu'un agent s'apprête à modifier ou à lancer est nommé avant, dans son plan d'exécution ; ce qu'il a modifié se lit après, comme pour toute autre variante |
| À faire | Une valeur modifiée marquée par rapport à l'étude d'origine, avec l'ancienne valeur à côté |
| À ne pas faire | Enregistrer une modification de l'étude d'origine quand l'utilisateur croit travailler sur une copie |

## 6. Le même travail sur toutes les surfaces

| | |
|---|---|
| Énoncé | Ce que fait l'interface se rejoue en ligne de commande, par l'API ou par un agent, avec les mêmes résultats |
| D'où il vient | Constante 1 ; F-PRJ-001, F-CLI-003, F-QUA-002, F-API-001, F-MCP-001 ; F-STU-014 (à l'étude) ; Mathieu, Thomas |
| Ce qu'il impose | L'interface n'a pas de chemin propre : elle agit sur le fichier d'étude que lisent la CLI, l'API et le MCP. Les mots de l'écran et ceux de la CLI désignent les mêmes objets. L'écran montre où se trouvent le fichier d'étude et le dossier de calcul, pour qu'un autre les rejoue. Afficher la commande équivalente est une ligne `à l'étude` (F-STU-014) : une maquette peut la montrer pour instruire, sans engager |
| À faire | Un réglage de l'écran qui correspond à un champ nommé du fichier d'étude |
| À ne pas faire | Une option qui n'existe que dans l'interface et change le résultat |

## 7. Pas de rendu plus fin que le calcul

| | |
|---|---|
| Énoncé | L'image ne suggère jamais une finesse, une physique ou une précision que le calcul n'a pas |
| D'où il vient | Ligne écartée F-STU-011 ; F-STU-005, F-STU-008 (à l'étude) ; cap (« un effet visuel sans calcul à la hauteur ne compte pas ») ; Hélène |
| Ce qu'il impose | Pas d'eau photoréaliste, ni reflets, ni écume. Toute interpolation d'affichage entre deux instants ou entre deux mailles est signalée. Une vue en relief porte la mention « vue en relief d'un calcul 2D ». Un calcul 2D n'est jamais présenté comme une étude d'ouvrage |
| À faire | « Affichage interpolé entre deux instants » sous le curseur, tant qu'il n'est pas sur un instant enregistré |
| À ne pas faire | Une animation lissée sans mention ; une vue en relief sans étiquette, qui laisse croire à un calcul 3D |

## 8. Les repères du métier

| | |
|---|---|
| Énoncé | L'écran parle la langue de l'hydraulicien et se lit sans traduction |
| D'où il vient | F-STU-004, F-STU-006, F-STU-007 ; Karim, Nadia |
| Ce qu'il impose | Unités écrites sur chaque axe, chaque légende et chaque valeur, en unités du système international. Virgule décimale. Palettes lisibles par les daltoniens, et jamais la couleur seule pour porter une information. Vocabulaire du métier : hauteur d'eau, débit, hydrogramme, sonde, section, coupe, profil en long, frottement, dossier de calcul, empreinte. Pas de mot d'informaticien quand un mot du métier existe |
| À faire | « Débit à la section du défilé, m³/s » |
| À ne pas faire | « Run 3 terminé » ; une palette rouge et verte seule pour séparer hausse et baisse |

## 9. L'état est toujours lisible

| | |
|---|---|
| Énoncé | À tout moment, l'utilisateur sait où en est l'étude, où en est le calcul, et ce qu'il doit faire si quelque chose bloque |
| D'où il vient | F-EXE-001, F-EXE-002, F-PRJ-002, F-QUA-003, F-QUA-006 ; Lucie, Nadia |
| Ce qu'il impose | La progression suit l'avancement réel du calcul. Les six états d'un calcul (en attente, en cours, terminé, échoué, annulé, interrompu) ont chacun un libellé et un signe distincts, et ne se confondent pas avec les marques d'un résultat (partiel, non convergé). Un message d'erreur dit quoi corriger, où, et avec quelle valeur attendue. Chaque écran est dessiné dans ses états vide, chargement, partiel, échec, non convergé et hors ligne. Aucun état ne laisse sans issue |
| À faire | « Condition à l'aval manquante. Choisir un niveau imposé ou une sortie libre » |
| À ne pas faire | « Erreur de validation » ; une barre de progression qui avance au temps d'horloge et non au temps simulé |

## 10. Local d'abord

| | |
|---|---|
| Énoncé | Le studio fonctionne sur la machine de l'utilisateur, et rien ne part chez un tiers sans son accord |
| D'où il vient | Constante 5 ; F-DIS-001, F-DIS-002, F-STU-010, F-PRJ-005 ; PRODUCT.md, section 1.4 |
| Ce qu'il impose | Le studio reste utilisable quand un service externe est coupé ; le fond de carte se coupe d'un geste. Avant tout appel à un service externe, l'écran dit ce qui sera envoyé et attend l'accord. Les données récupérées vont dans un cache local, et l'écran dit quand il s'en sert. Aucun compte n'est demandé |
| À faire | « La récupération du relief envoie l'emprise de l'étude au service public. Continuer ? » |
| À ne pas faire | Charger le fond de carte à l'ouverture sans moyen de le couper ; un écran vide quand le réseau manque |

## Quand deux principes tirent en sens contraire

La règle de personas.md tranche : l'outil ne décide pas à la place de l'ingénieur (principe 1), et un résultat ne se montre jamais sans ses limites (principe 2). Par exemple, la sobriété d'un écran ne justifie jamais de replier une limite ; la simplicité d'un parcours ne justifie jamais de préremplir une valeur sans le dire.

## Comment s'en servir

- **Maquettes.** Chaque page de maquette respecte les dix principes. Un écart volontaire est écrit sur la page, avec sa raison.
- **Revue.** La grille fixe de la revue des maquettes ([r0-produit.md](../plans/r0-produit.md), lot R-D3) s'appuie sur eux : repérage, vocabulaire du métier, retour d'état, prévention des erreurs, lisibilité de la qualité et des limites.
- **Révision.** Un principe change par une PR qui cite la ligne de PRODUCT.md ou le persona qui le justifie.
