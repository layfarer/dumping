# hello-tofu: learn OpenTofu with a Rust app and Docker

OpenTofu builds an image and runs N containers of a small Rust app, all on your own machine.
No cloud account and no cost, but the workflow is the same as with AWS or GCP.

## 1. Big picture

```
 *.tf files (desired state)          state file              the real world
 "I want 2 containers"    --plan-->  "what I created"  --->  Docker daemon
                          <--diff--  (terraform.tfstate)     (actual state)
                          --apply--> update state + make the changes
```

**Infrastructure as Code** means describing infrastructure in text files that can be version controlled, reviewed and repeated, instead of clicking in a console. OpenTofu compares *what you wrote* with the *state* and with *reality*, then performs only the difference.

**OpenTofu vs Terraform**: OpenTofu is a fork of Terraform (created after Terraform changed its license) and is governed by the Linux Foundation. It uses the same HCL language and the same providers. The CLI command changes from `terraform` to `tofu`. Everything here applies to both.

## 2. Prerequisites and setup (macOS)

| Tool | Why | Install |
|---|---|---|
| Container runtime | The Docker provider talks to its daemon | Docker Desktop (`brew install --cask docker`), OrbStack or Colima |
| OpenTofu | The `tofu` CLI | `brew install opentofu` |
| Rust (optional) | Only to run the app directly with `cargo run`. Docker builds it for you | `rustup` |

Start the container runtime first, then verify:

```bash
docker version        # both Client and Server sections must appear
tofu version
```

Generate a Cargo lockfile once, so the image build is reproducible (the Dockerfile and `cargo-chef` both use it):

```bash
cargo generate-lockfile
```

### Telling OpenTofu where Docker is

The provider connects to `unix:///var/run/docker.sock` by default. Some runtimes put the socket elsewhere. If OpenTofu cannot reach the daemon, find the real endpoint and export it:

```bash
docker context inspect --format '{{.Endpoints.docker.Host}}'
export DOCKER_HOST=unix://$HOME/.docker/run/docker.sock     # example for Docker Desktop
```

Typical locations are `~/.docker/run/docker.sock` (Docker Desktop), `~/.orbstack/run/docker.sock` (OrbStack) and `~/.colima/default/docker.sock` (Colima). Always prefer the path printed by the command above.

## 3. Core concepts

| Concept | Key idea | Where |
|---|---|---|
| **Provider** | Plugin that talks to one API (Docker, AWS, ...). `tofu init` downloads it | `versions.tf` |
| **Resource** | One thing you want to exist (image, container, network, EC2, ...) | `main.tf` |
| **Variable** | Input of the config, with a type and validation | `variables.tf` |
| **Locals** | Computed values used inside the config to avoid repetition | `main.tf` |
| **Output** | Values printed after apply and readable with `tofu output` | `outputs.tf` |
| **State** | Records which real object belongs to which resource in the config. Without it OpenTofu does not know what it created | `terraform.tfstate` (created on apply) |
| **Plan and apply** | `plan` shows what would change (dry run). `apply` does it | CLI |
| **Dependency graph** | If resource A references resource B, B is created first. Inferred automatically, no ordering needed | `docker_image.app.image_id` inside the container |
| **for_each** | Creates many resources from one map, each with a stable key (`app-0`, `app-1`) | `docker_container.app` |

Core mindset: **declarative**. You do not write "create a container". You write "there must be 2 containers like this" and OpenTofu works out what to create, update, replace or destroy.

## 4. How the project fits together

| File | Role |
|---|---|
| `src/main.rs` | Rust app that reads `GREETING`, `ENVIRONMENT` and `INSTANCE` from env vars set by OpenTofu |
| `Dockerfile` | 4-stage build using `cargo-chef` (below) |
| `.dockerignore` | Keeps `target`, `.git`, `infra` and `README.md` out of the build context |
| `infra/versions.tf` | OpenTofu version and the `kreuzwerker/docker` provider |
| `infra/variables.tf` | Inputs: project name, environment, greeting, instance count, base port |
| `infra/main.tf` | Network, image build, and one container per instance |
| `infra/outputs.tf` | URL of each instance and the image id |

### The Dockerfile and cargo-chef

Compiling dependencies is the slow part of a Rust image build, and Docker can only reuse a layer if its inputs did not change. `cargo-chef` makes that work:

| Stage | What it does |
|---|---|
| `chef` | Rust toolchain plus the `cargo-chef` tool. Cached after the first build |
| `planner` | Produces `recipe.json`, a description of the dependencies only |
| `builder` | `cargo chef cook` compiles just the dependencies from the recipe (cached until the recipe changes), then the real source is copied and the app is built |
| `runtime` | Small Debian image with only the binary, running as a non-root user |

Result: editing `src/main.rs` rebuilds only the final compile. Changing `Cargo.toml` or `Cargo.lock` rebuilds the dependency layer too. The first build also installs `cargo-chef`, which takes a few minutes, but that layer is cached afterwards.

The image resource in `main.tf` has `triggers` with a hash of the source files. OpenTofu cannot see inside the Docker build context, so without it a code change would not trigger a rebuild.

## 5. Run it

```bash
cd infra
tofu init        # download the provider, create .terraform/ and .terraform.lock.hcl
tofu fmt         # format the code
tofu validate    # check syntax and types
tofu plan        # show what would be created, changes nothing
tofu apply       # type yes to proceed (the first Rust build is slow)

tofu output      # show each instance URL
curl localhost:8080
curl localhost:8081
```

Each response shows the greeting, the environment and the instance name, all coming from the `.tf` files.

## 6. Experiments

For each one: edit, run `tofu plan`, read the symbol at the start of each line, then `tofu apply`.

| Symbol | Meaning |
|---|---|
| `+` | create |
| `~` | update in place |
| `-/+` | destroy and create again (**replace**) |
| `-` | destroy |

1. **Idempotency**: run `tofu apply` a second time. The result is `No changes` because the config already matches reality.
2. **Scale (for_each)**: change `instance_count` from 2 to 3 and only `app-2` is created, `app-0` and `app-1` are untouched. Go from 3 to 1 and `app-1` and `app-2` are destroyed. This is why `for_each` with stable keys beats index-based lists.
3. **Replace vs update**: run `tofu plan -var greeting="Hi"`. The container env changed, so you see `-/+`. Look for the `# forces replacement` marker to learn which attribute caused it.
4. **Drift**: delete a container by hand with `docker rm -f hello-tofu-app-0`, then run `tofu plan`. OpenTofu refreshes, notices reality differs from state, and proposes to create it again. This is why you should not change managed infrastructure by hand.
5. **Code change**: edit some text in `src/main.rs` and run `tofu plan`. The `triggers.source_hash` changes, so the image is rebuilt and the containers are replaced. Try removing `triggers` to see that OpenTofu would not notice the change.
6. **Watch the cargo-chef cache**: from the repo root run `docker build -t hello-tofu:test .`, touch `src/main.rs`, and run it again. The `cargo chef cook` step shows as `CACHED`, and only the final `cargo build` reruns. Then change a dependency version in `Cargo.toml` and watch `cook` run again.
7. **Dependency graph**: `tofu graph` prints a DOT graph. Containers depend on the image and the network.
8. **State**: `tofu state list` and `tofu state show 'docker_container.app["app-0"]'`. Never edit or delete `terraform.tfstate` by hand.
9. **Validation**: set `instance_count = 10` and run `tofu plan`. The error appears immediately, before Docker is touched.
10. **Override variables**: copy `terraform.tfvars.example` to `terraform.tfvars` and plan again. Also try `TF_VAR_greeting=...` in your shell.

## 7. Cleanup

**Step 1: destroy what OpenTofu created**

```bash
cd infra
tofu plan -destroy     # preview exactly what will be removed
tofu destroy           # type yes
```

This removes the containers, the network and the image (the image resource does not set `keep_locally`, so it is removed too). Verify:

```bash
docker ps -a --filter name=hello-tofu
docker network ls
docker images hello-tofu
```

**Step 2: remove Docker leftovers**

`tofu destroy` does not touch the Docker build cache, and the `cargo-chef` layers can take a lot of space:

```bash
docker system df             # see disk usage
docker builder prune         # remove the build cache
docker rmi rust:1.90-slim-bookworm debian:bookworm-slim    # base images, only if no other project needs them
```

**Step 3: local files**

| File or folder | What to do |
|---|---|
| `infra/terraform.tfstate` and `.backup` | Delete only after a successful destroy. If you delete them while resources exist, OpenTofu forgets them. Never commit state files |
| `infra/.terraform/` | Downloaded providers. Safe to delete, `tofu init` recreates it |
| `infra/.terraform.lock.hcl` | Keep and commit. It pins provider versions |
| `infra/terraform.tfvars` | Your local overrides. Delete when you no longer need them |
| `target/` | `cargo clean` |

**If the state is lost or destroy fails**, remove the objects by hand:

```bash
docker rm -f $(docker ps -aq --filter name=hello-tofu)
docker network rm hello-tofu-net
docker rmi hello-tofu:latest
```

## 8. Troubleshooting

| Symptom | Likely cause and fix |
|---|---|
| Error mentioning pinging the Docker server | The runtime is not running, or the socket is not at the default path. Start it and set `DOCKER_HOST` (see setup) |
| `port is already allocated` | Another process or container uses the port. Use `-var base_port=9090` or stop the other one |
| `Inconsistent dependency lock file` | Run `tofu init -upgrade` |
| `Error acquiring the state lock` | Another `tofu` process is running, or a previous one crashed. Use `tofu force-unlock <ID>` only if you are sure nothing else is running |
| Image build fails but the error is vague | The provider output is terse. Run `docker build -t hello-tofu:test .` from the repo root to see the full log |
| `instance_count must be between 1 and 5` | The validation block is working as intended |
| Plan wants to replace containers every time | Something in the container config changes on each run. Read the `# forces replacement` line in the plan |

## 9. From local to cloud

Only the provider and resources change. The workflow stays `init`, `plan`, `apply`.

- `docker_container` corresponds to `aws_instance`, and `docker_network` to `aws_vpc`.
- Put state in a **remote backend** (for example S3) so a team shares it and gets locking.
- Separate `dev` and `prod` with variable files or workspaces.

## 10. Where to go next

- **Modules**: package resources into reusable blocks (`module "app" { source = "./modules/app" }`).
- **Data sources**: read existing information without creating anything (`data "..."`).
- **Remote backend and state locking**.
- `tofu import`: bring an existing resource under management.
- `lifecycle` options: `prevent_destroy`, `create_before_destroy`, `ignore_changes`.
- Avoid provisioners unless nothing else works. Prefer prebuilt images or cloud-init.

## Project layout

```
.
├── Cargo.toml
├── Dockerfile                  # 4-stage build with cargo-chef
├── .dockerignore
├── src/main.rs                 # app that reads its config from env vars
└── infra/
    ├── versions.tf             # OpenTofu and provider versions
    ├── variables.tf            # inputs
    ├── main.tf                 # network, image, containers
    ├── outputs.tf              # URLs
    └── terraform.tfvars.example
```
