FROM mcr.microsoft.com/devcontainers/base:ubuntu-24.04
RUN apt-get update && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
    clang-18 build-essential python3 python3-venv curl ca-certificates unzip fonts-noto-core \
    && rm -rf /var/lib/apt/lists/*
COPY install.sh /tmp/install-jaba.sh
RUN sh /tmp/install-jaba.sh /opt/jaba && rm /tmp/install-jaba.sh
ENV PATH="/opt/jaba/bin:${PATH}"
