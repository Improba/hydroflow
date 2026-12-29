# Image figee de l'oracle TELEMAC-2D v9.1.2 (CPU, sequentiel, gfortran). Lot R-B3 du projet HydroFlow.
FROM debian:12@sha256:b67460dbc208490b4a9bc304fbf64bdbba683ac535343686e2fe5639eeffd9e6
LABEL project=hydroflow lot=R-B3 telemac.tag=v9.1.2 telemac.commit=8546cd55332509d967ca15b08670eca802f3356d
ENV DEBIAN_FRONTEND=noninteractive
RUN apt-get update && apt-get install -y --no-install-recommends \
    git git-lfs ca-certificates build-essential gfortran cmake make perl \
    python3 python3-numpy python3-scipy python3-matplotlib python3-dev python3-pip \
 && rm -rf /var/lib/apt/lists/*

# Sources : etiquette v9.1.2 (objet de l'etiquette annotee eaa9096e..., commit 8546cd55...). Git LFS requis pour les .slf.
RUN export GIT_LFS_SKIP_SMUDGE=1 && git clone https://gitlab.pam-retd.fr/otm/telemac-mascaret /opt/telemac \
 && cd /opt/telemac && git checkout 8546cd55332509d967ca15b08670eca802f3356d \
 && git lfs install --local && git lfs pull --include="examples/telemac2d/dambreak/*,examples/telemac2d/malpasset/*,examples/telemac2d/goutteo/*" \
 && git rev-parse HEAD > /opt/telemac-commit.txt && git describe --tags >> /opt/telemac-commit.txt

# Construction sequentielle (sans MPI, MED, MUMPS, AED2, GOTM), 8 fils au plus
ENV HOMETEL=/opt/telemac BUILD_DIR=/opt/telemac/builds/gfortran BUILD_TYPE=Release
RUN cd /opt/telemac && cmake -S . -B $BUILD_DIR -G "Unix Makefiles" -DCMAKE_BUILD_TYPE=Release \
    -DCMAKE_Fortran_COMPILER=gfortran -DUSE_MPI=OFF -DUSE_MED=OFF -DUSE_MUMPS=OFF -DUSE_AED2=OFF -DUSE_GOTM=OFF \
 && cmake --build $BUILD_DIR --parallel 8 --target homere_telemac2d build_commands 2>&1 | tail -40

# Environnement d'execution
ENV PATH=/opt/telemac/scripts/python3:$PATH PYTHONPATH=/opt/telemac/scripts/python3 PYTHONUNBUFFERED=1 \
    LD_LIBRARY_PATH=/opt/telemac/builds/gfortran/lib SYSTELCFG=/opt/telemac/builds/gfortran/systel.cfg
RUN useradd -m -u 1000 runner
USER 1000
WORKDIR /work
