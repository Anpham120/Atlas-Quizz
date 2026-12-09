FROM ubuntu:24.04
ARG VCS_REF
LABEL org.opencontainers.image.source="https://github.com/Anpham120/Atlas-Quizz" \
      org.opencontainers.image.revision="${VCS_REF}"
WORKDIR /app
COPY atlas-quizz ./atlas-quizz
COPY public ./public
COPY resources/views ./resources/views
USER 65534:65534
ENTRYPOINT ["/app/atlas-quizz"]
