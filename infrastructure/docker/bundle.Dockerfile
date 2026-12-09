FROM ubuntu:24.04
ARG VCS_REF
LABEL org.opencontainers.image.source="https://github.com/Anpham120/Atlas-Quizz" \
      org.opencontainers.image.revision="${VCS_REF}"
WORKDIR /app
COPY --chown=65534:65534 atlas-quizz ./atlas-quizz
COPY --chown=65534:65534 public ./public
COPY --chown=65534:65534 resources/views ./resources/views
USER 65534:65534
ENTRYPOINT ["/app/atlas-quizz"]
