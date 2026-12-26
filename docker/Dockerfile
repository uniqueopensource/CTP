FROM rust:alpine AS build
RUN apk add --no-cache musl-dev g++ make python3
WORKDIR /work
COPY Cargo.toml Cargo.lock ./
COPY crates crates
RUN cargo build --release --locked -p ctp-cli && mkdir /state && chmod 700 /state && chown 65532 /state
FROM scratch
COPY --from=build /work/target/release/ctp /ctp
COPY --from=build --chown=65532:65532 /state /state
USER 65532:65532
ENV CTP_HOME=/state
ENTRYPOINT ["/ctp"]
CMD ["proxy"]
