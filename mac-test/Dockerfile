FROM ubuntu:24.04
COPY lib/ /opt/tiandy/lib/
COPY mac-test/receiver /opt/tiandy/receiver
ENV LD_LIBRARY_PATH=/opt/tiandy/lib
WORKDIR /opt/tiandy
USER 65534:65534
ENTRYPOINT ["/opt/tiandy/receiver"]
