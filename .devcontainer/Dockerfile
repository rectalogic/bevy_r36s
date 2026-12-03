FROM rust:latest

RUN rustup component add clippy rustfmt
RUN apt-get update && apt-get install -y libwayland-dev libasound2-dev libudev-dev
# Zed wipes PATH https://github.com/zed-industries/zed/issues/53529
RUN echo 'export PATH="$CARGO_HOME/bin:$PATH"' >> /etc/profile
