<div>
  <div align="center" style="display: block; text-align: center;">
    <img src="https://avatars.githubusercontent.com/u/373980178" height="120" width="120" style="border-radius: 100%;" />
  </div>
  <h1 align="center">BuckMe</h1>
  <h4 align="center">BuckMe Services, Channels and Libraries monorepo</h4>
</div>

## Development

### Getting started

Required software:

| Tool         | Used for                                  | Install (macOS)                        |
| ------------ | ----------------------------------------- | -------------------------------------- |
| Rust >= 1.99 | building the workspace (Topcoat needs it) | [rustup.rs](https://rustup.rs)         |
| Docker       | building the service images               | Docker Desktop                         |
| SQLx CLI     | database related commands                 | `cargo install sqlx-cli`               |
| Helm         | installing Kubernetes deps                | `brew install helm`                    |
| minikube     | the local Kubernetes cluster              | `brew install minikube`                |
| kubectl      | talking to the cluster                    | `brew install kubectl`                 |
| just         | the project's command runner (`Justfile`) | `brew install just`                    |
| Nextest      | running tests                             | `cargo install cargo-nextest --locked` |
