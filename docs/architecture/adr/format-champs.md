# Conserver et échanger les champs

Proposition E3, point O5. Accord ciblé du contradicteur GPT-6.2 Sol sur les chiffres et les témoins, second fournisseur : non disponible.

**Question.** Un champ écrit en Rust est-il relisible avec les outils de l’ingénieur ?
Le [rapport](../../../validation/reports/gates/r0/e3-archive.json) compare les empreintes des trois
composantes sur 61 instants du Reyran. Le calcul fictif sert ici uniquement de jeu d’échange.

**Constats.** En Zarr v3 par blocs simples, gzip et Zstandard conservent 183 champs sur 183
dans xarray, QGIS, GDAL et Chrome. Le témoin modifié n’en conserve que 182.
Un bloc absent peut être remplacé silencieusement par une valeur de remplissage.
QGIS refuse les fragments testés et le mélange d’octets avant gzip. Le témoin NetCDF passe
dans xarray mais n’établit pas l’accord avec QGIS.

**Choix proposé.** Conserver Zarr v3, un tableau par variable, blocs simples sans arrondi.
Écrire les axes, l’ordre des lignes, l’absence et le repère. Contrôler la présence et l’empreinte
des blocs avec un inventaire externe avant lecture. Commencer par gzip, sans fragmentation.
Comparer un profil Rust restreint à zarrs avant de figer la bibliothèque.

**Coût.** Lors du test statique musl, le prototype restreint se construit en 99 s, sans source C.
zarrs avec filesystem, gzip, sharding et crc32c demande 333 s et 15 fichiers C.
La configuration par défaut échoue. Ces durées isolées dépendent des caches.
Le binaire statique restreint reproduit à l’octet près l’archive Zstandard de référence.

**Rouvrir** si le temps d’accès à une sonde, la reprise après interruption ou le nombre de fichiers
devient limitant. Le banc disponible ne départage pas les codecs en débit et taille.
