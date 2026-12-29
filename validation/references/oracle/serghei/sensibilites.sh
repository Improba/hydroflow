#!/bin/bash
# Variantes informatives (hors verdict) + bonus Stoker. Chaque cas : generer.py puis lancer.sh
cd "${SERGHEI_WORKDIR:?dossier de travail hors dépôt, à fournir}"
run() { # nom n hL hR dry cfl bc
  python3 cas/generer.py cas/$1/input $2 $3 $4 $5 $6 10 5 6.0 $7 \
    && sorties/lancer.sh cas/$1/input sorties/$1 4 > sorties/$1.log 2>&1
  grep -h "Time elapsed" sorties/$1.log | sed "s/^/$1 /"; }
run r1000_dry1e-3 1000 0.005 0.0 1e-3 0.5 REFLECTIVE
run r1000_dry1e-9 1000 0.005 0.0 1e-9 0.5 REFLECTIVE
run r1000_cfl0.25 1000 0.005 0.0 1e-6 0.25 REFLECTIVE
run r1000_cfl0.45 1000 0.005 0.0 1e-6 0.45 REFLECTIVE
run r1000_transmissive 1000 0.005 0.0 1e-6 0.5 TRANSMISSIVE
run r10000_dry1e-3 10000 0.005 0.0 1e-3 0.5 REFLECTIVE
run r10000_dry1e-9 10000 0.005 0.0 1e-9 0.5 REFLECTIVE
run r10000_cfl0.25 10000 0.005 0.0 1e-6 0.25 REFLECTIVE
run r10000_cfl0.45 10000 0.005 0.0 1e-6 0.45 REFLECTIVE
run s1000 1000 0.005 0.001 1e-6 0.5 REFLECTIVE
