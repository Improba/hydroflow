#!/bin/bash
# usage: lancer.sh <dossier_entree_relatif_a_serghei/> <dossier_sortie_relatif (inexistant)> [fils]
W=${SERGHEI_WORKDIR:?dossier de travail hors dépôt, à fournir}
docker run --rm --network none --label project=hydroflow --label lot=R-B3 -u 1000:1000 -v $W:/work \
  hydroflow-oracle-serghei:1.0 nice -n 10 /opt/v1/serghei/bin/serghei /work/$1/ /work/$2/ ${3:-2}
