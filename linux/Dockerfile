# syntax=docker/dockerfile:1
FROM debian:trixie-slim AS browser
RUN apt-get update && apt-get install -y --no-install-recommends \
    chromium dbus-x11 fluxbox fonts-liberation novnc python3 websockify \
    x11-utils x11vnc xvfb ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd --gid 1000 browser \
    && useradd --uid 1000 --gid 1000 --create-home browser \
    && mkdir -p /data/profile && chown -R browser:browser /data
RUN apt-get update && apt-get install -y --no-install-recommends wmctrl \
    && rm -rf /var/lib/apt/lists/*
COPY --chmod=755 scripts/ /opt/hub/
# Avoid CRLF when built from a Windows checkout.
RUN sed -i 's/\r$//' /opt/hub/*.sh
ENV DISPLAY=:99 HOME=/tmp/browser-home XDG_RUNTIME_DIR=/tmp/runtime-browser
USER 1000:1000
EXPOSE 6080
HEALTHCHECK --interval=15s --timeout=5s --start-period=40s --retries=4 \
    CMD ["/opt/hub/healthcheck.sh"]
ENTRYPOINT ["/opt/hub/start.sh"]

FROM debian:trixie-slim AS gateway
RUN apt-get update && apt-get install -y --no-install-recommends nginx ca-certificates \
    && rm -rf /var/lib/apt/lists/*
COPY nginx.conf /etc/nginx/nginx.conf
COPY web/ /srv/hub/
USER 33:33
EXPOSE 8080
CMD ["nginx", "-g", "daemon off;"]
