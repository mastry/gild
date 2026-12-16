FROM erlang:alpine

ARG TARGETARCH
COPY gild-${TARGETARCH} /bin/gild
COPY gild-${TARGETARCH}.sbom.spdx.json /opt/sbom/

CMD ["gild"]
