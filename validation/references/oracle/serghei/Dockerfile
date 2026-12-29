# Image figee de l'oracle SERGHEI-SWE v2.1.0 (CPU, OpenMP). Lot R-B3 du projet HydroFlow.
FROM debian:12@sha256:b67460dbc208490b4a9bc304fbf64bdbba683ac535343686e2fe5639eeffd9e6
LABEL project=hydroflow lot=R-B3 serghei.tag=v2.1.0 serghei.commit=f2e81b8562429f454310cabf5a8b5c381993bd2b
ENV DEBIAN_FRONTEND=noninteractive
RUN apt-get update && apt-get install -y --no-install-recommends \
    git ca-certificates build-essential cmake pkg-config libpnetcdf-dev \
    openmpi-bin libopenmpi-dev netcdf-bin python3 \
 && rm -rf /var/lib/apt/lists/*

# Sources : etiquette v2.1.0 (objet de l'etiquette annotee 8173d1ad..., commit f2e81b85...)
RUN git clone https://gitlab.com/serghei-model/serghei /opt/serghei \
 && cd /opt/serghei && git checkout f2e81b8562429f454310cabf5a8b5c381993bd2b \
 && git submodule update --init kokkos PnetCDF \
 && git submodule status > /opt/serghei-submodules.txt \
 && git rev-parse HEAD > /opt/serghei-commit.txt

# Cas d'essai publies, epingles par commit
RUN git clone https://gitlab.com/serghei-model/serghei_testcases /opt/testcases \
 && cd /opt/testcases && git checkout 3e009188b35708d67159c2024a09305413575cd7 \
 && git rev-parse HEAD > /opt/testcases-commit.txt && rm -rf /opt/testcases/.git

# Kokkos (OpenMP + Serial, CPU) puis SERGHEI-SWE seul
RUN cd /opt/serghei && sed -i 's/make -j4/make -j8/' buildKokkos && bash buildKokkos
RUN cd /opt/serghei && cmake . -DCMAKE_BUILD_TYPE=Release && make -j8 && ls -la bin || find . -name serghei -type f
RUN useradd -m -u 1000 runner
USER 1000
WORKDIR /work
