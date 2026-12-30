FROM debian@sha256:b67460dbc208490b4a9bc304fbf64bdbba683ac535343686e2fe5639eeffd9e6 AS loopback-build
RUN apt-get update && apt-get install -y --no-install-recommends gcc libc6-dev
COPY loopback.c /src/loopback.c
RUN cc -shared -fPIC -O2 -Wall -Wextra -Werror -o /loopback.so /src/loopback.c -ldl

FROM debian@sha256:b67460dbc208490b4a9bc304fbf64bdbba683ac535343686e2fe5639eeffd9e6

LABEL project=hydroflow component=local-slurm
RUN printf '#!/bin/sh\nexit 101\n' > /usr/sbin/policy-rc.d \
    && chmod 755 /usr/sbin/policy-rc.d \
    && apt-get update \
    && apt-get install -y --no-install-recommends \
        munge=0.5.15-2+deb12u1 \
        slurm-client=22.05.8-4+deb12u3 \
        slurmctld=22.05.8-4+deb12u3 \
        slurmd=22.05.8-4+deb12u3 \
    && rm -rf /var/lib/apt/lists/* /etc/munge/munge.key \
    && useradd --create-home --uid 10001 hydroflow
COPY slurm.conf cgroup.conf /etc/slurm/
COPY start.sh /usr/local/bin/start-slurm
COPY --from=loopback-build /loopback.so /usr/local/lib/slurm-loopback.so
ENV LD_PRELOAD=/usr/local/lib/slurm-loopback.so
ENTRYPOINT ["/usr/local/bin/start-slurm"]
