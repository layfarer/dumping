# hello-k8s: learn Docker and Kubernetes with a tiny Rust app

A small axum app where every piece maps to one Docker or Kubernetes concept.
The goal is to understand the **big picture**, not to memorize YAML.

## 1. Big picture

```
 source code --docker build--> IMAGE --docker run--> CONTAINER
 (Rust)        (Dockerfile)   (packaged, immutable)  (a running, isolated process)

 Kubernetes = manages MANY containers across MANY machines:

   Deployment --creates/keeps--> Pod, Pod, Pod <--routes-- Service <-- client
   (desired state: 3 replicas)   (run containers)          (stable address + load balancer)
        ^
   ConfigMap (configuration kept outside the image)
```

- **Docker** solves "it works on my machine": app and dependencies are packed into one image that runs the same everywhere.
- **Kubernetes** solves "run many containers in production": it restarts crashed containers, scales, does rolling updates and load balancing.

What each file demonstrates:

| Piece | Concept |
|---|---|
| `GREETING` env var in `src/main.rs` | Config outside the image (`docker run -e`, ConfigMap) |
| `served_by` field in the response | Which container or Pod answered (Service load balancing) |
| `/healthz`, `/readyz` | Liveness and readiness probes |
| `SIGTERM` handler | Graceful shutdown when a container or Pod is stopped |
| Bind to `0.0.0.0` | Reachable from outside the container |

## 2. Prerequisites and setup (macOS)

| Tool | Why | Install |
|---|---|---|
| Container runtime | Builds and runs images. kind also uses it to run cluster nodes as containers | `brew install --cask docker` (Docker Desktop), or OrbStack, or Colima |
| kind | Local Kubernetes cluster ("Kubernetes IN Docker") | `brew install kind` |
| kubectl | CLI that talks to the cluster | `brew install kubectl` |
| Rust (optional) | Only needed to run the app with `cargo run`. Docker builds it for you | `rustup` |

Start the container runtime first (open Docker Desktop, OrbStack or Colima), then verify everything:

```bash
docker version        # both Client and Server sections must appear
kind version
kubectl version --client
```

Generate a lockfile once so builds are reproducible, and commit it:

```bash
cargo generate-lockfile
```

Create the local cluster (this pulls the kind node image, so the first run takes a minute):

```bash
kind create cluster            # cluster name defaults to "kind"
kubectl get nodes              # the node must show STATUS Ready
kubectl config current-context # should print kind-kind
```

If you pass `--name dev` to `kind create cluster`, remember to pass the same `--name dev` to every later `kind` command.

## 3. Docker: the ideas that matter

| Concept | Key idea |
|---|---|
| **Image** | Read-only template made of layers. Build once, run anywhere |
| **Container** | A running process from an image, isolated with namespaces and cgroups. **Not a VM**, it shares the host kernel |
| **Layer cache** | Each Dockerfile instruction is a layer. Put things that change rarely (dependencies) first and things that change often (source) last |
| **Multi-stage build** | Stage 1 has the full toolchain to compile (big). Stage 2 only copies the binary (small) |
| **Build context** | The folder sent to the Docker daemon on `docker build`. `.dockerignore` trims it |

### Run it with Docker

```bash
docker build -t hello-k8s:0.1.0 .
docker run --rm -p 8080:8080 -e GREETING="Hi from Docker" hello-k8s:0.1.0
```

In another terminal:

```bash
curl localhost:8080
curl localhost:8080/healthz
```

Observe: `served_by` is the container id and `GREETING` came from an env var, not from the image.

Commands worth knowing:

```bash
docker images                     # list images
docker ps                         # running containers (add -a for stopped ones)
docker logs <container>           # stdout of a container
docker exec -it <container> sh    # open a shell inside (the runtime image is Debian slim)
docker history hello-k8s:0.1.0    # inspect the layers
docker system df                  # how much disk Docker is using
```

### How the Dockerfile works

1. **Builder stage** (`rust:1.90-slim-bookworm`): copies only `Cargo.toml` and `Cargo.lock`, builds a dummy `main.rs` so dependencies land in their own cached layer, then copies the real `src` and builds again. Editing code only invalidates the last layers.
2. **Runtime stage** (`debian:bookworm-slim`): copies the binary only and runs as a non-root user. It must use the same Debian release as the builder, otherwise the glibc versions can differ and the binary fails to start.

This dummy-`main.rs` trick is the manual way to cache dependencies. The `hello-tofu` project in this series uses `cargo-chef`, which automates it.

### What `.dockerignore` does

```
target
.git
k8s
README.md
```

- `target` is the important one. The local Rust build folder can be hundreds of MB and the image builds its own copy anyway.
- `.git` history does not belong in an image.
- `k8s` and `README.md` are not needed for the build, and ignoring them means editing YAML or docs does not invalidate the `COPY` layer cache.
- Never ignore `Cargo.toml`, `Cargo.lock` or `src`. The build needs them.
- Consider adding `.env`, `*.pem` and `.DS_Store` so secrets and macOS junk never enter an image.

## 4. Kubernetes: the five objects that matter

| Object | Key idea | File |
|---|---|---|
| **Pod** | Smallest unit, wraps one (or a few) containers. Pods are ephemeral, a replacement gets a new IP | created by the Deployment |
| **Deployment** | Declares the **desired state** ("3 Pods like this"). A controller keeps comparing actual vs desired and fixes the difference | `k8s/deployment.yaml` |
| **Service** | Stable address and load balancer in front of Pods, finds them by **label selector** | `k8s/service.yaml` |
| **ConfigMap** | Configuration kept outside the image, injected as env vars | `k8s/configmap.yaml` |
| **Probes** | `liveness` failing means restart the container. `readiness` failing means stop sending traffic | inside `deployment.yaml` |

Core mindset: **declarative**. You do not say "run 3 containers". You declare "I want 3 Pods like this" and Kubernetes makes it true and keeps it true.

### Run it on Kubernetes

```bash
# 1. Build the image and load it into the kind node.
#    A kind cluster cannot see images in your local Docker, it has its own image store.
docker build -t hello-k8s:0.1.0 .
kind load docker-image hello-k8s:0.1.0

# 2. Apply all manifests
kubectl apply -f k8s/

# 3. Observe
kubectl get pods -o wide
kubectl get deploy,svc,cm
kubectl rollout status deploy/hello-k8s

# 4. Reach the Service from your machine
kubectl port-forward svc/hello-k8s 8080:80
curl localhost:8080
```

`port-forward` connects to one specific Pod, so you will not see load balancing through it. To see it, call the Service from inside the cluster:

```bash
kubectl run curl --rm -it --image=curlimages/curl --restart=Never --command -- sh
```

Inside that shell run `curl -s hello-k8s` several times and watch `served_by` change. The Service name resolves through cluster DNS.

## 5. Experiments

Keep `kubectl get pods -w` open in a second terminal while you try these.

1. **Self-healing**: `kubectl delete pod <pod-name>`. The Deployment immediately creates a replacement.
2. **Scale**: `kubectl scale deploy/hello-k8s --replicas=5`, then `--replicas=1`.
3. **Change config**: edit `GREETING` in `configmap.yaml`, run `kubectl apply -f k8s/`, then `kubectl rollout restart deploy/hello-k8s`. Env vars are only read when a container starts, so Pods must restart.
4. **Rolling update**: change the code, build `hello-k8s:0.2.0`, `kind load docker-image hello-k8s:0.2.0`, then `kubectl set image deploy/hello-k8s hello-k8s=hello-k8s:0.2.0`. New Pods come up as old ones go away with no downtime. Undo with `kubectl rollout undo deploy/hello-k8s`.
5. **Readiness**: change the readiness probe path in `deployment.yaml` to `/nope` and apply. The new Pods never become Ready, the rollout stalls, and the old Pods keep serving traffic. Check `kubectl get endpointslices -l kubernetes.io/service-name=hello-k8s` to see which Pods receive traffic.
6. **Liveness**: change the liveness probe path to `/nope` and apply. The `RESTARTS` column keeps growing because Kubernetes kills the container each time the probe fails.
7. **Debug toolkit**: `kubectl describe pod <pod>` (events at the bottom), `kubectl logs <pod>` (add `--previous` after a crash), `kubectl exec -it <pod> -- sh`.

Be careful when reusing a tag. If you rebuild and reload the same tag, running Pods do not restart on their own. Use a new tag or `kubectl rollout restart`.

## 6. Cleanup

Pick the level you need, each level includes the ones before it.

**Level 1: remove the workload**

```bash
# Stop any running port-forward with Ctrl+C first
kubectl delete -f k8s/
```

**Level 2: pause the cluster without deleting it**

kind has no stop command, so stop the node container instead:

```bash
docker stop kind-control-plane
docker start kind-control-plane   # resume later
```

**Level 3: delete the cluster**

```bash
kind delete cluster               # add --name <name> if you named it
kind get clusters                 # should print nothing
kubectl config get-contexts       # the kind-kind context should be gone
```

If a stale context remains, remove it with `kubectl config delete-context kind-kind`.

**Level 4: remove Docker leftovers**

```bash
docker ps -a                                  # find stray containers
docker rm -f <container_id>
docker container prune                        # remove all stopped containers

docker rmi hello-k8s:0.1.0                    # the app image
docker images kindest/node                    # kind node image, roughly 1 GB
docker rmi kindest/node:<tag>

docker system df                              # see what is using disk
docker builder prune                          # build cache
docker image prune -a                         # every image not used by a container
```

`docker system prune -a` does all of the above at once. It also removes images of other projects that have no running container, so read the confirmation prompt before answering `y`.

**Level 5: local build output**

```bash
cargo clean                                   # removes target/
```

## 7. Troubleshooting

| Symptom | Likely cause and fix |
|---|---|
| `ERROR: no nodes found for cluster "kind"` | No cluster with that name is running. Run `kind get clusters`. Create it with `kind create cluster`, or pass `--name`. If the cluster exists but the node container stopped, run `docker start kind-control-plane` |
| `Cannot connect to the Docker daemon` | The container runtime is not running. Start Docker Desktop, OrbStack or Colima |
| Pod status `ErrImagePull` or `ImagePullBackOff` | The image is not inside kind. Run `kind load docker-image hello-k8s:0.1.0` and make sure the tag matches the manifest exactly. Avoid the `latest` tag because it defaults to always pulling |
| Pod status `CrashLoopBackOff` | The container keeps exiting. Run `kubectl logs <pod> --previous` and `kubectl describe pod <pod>` |
| Pod is Running but `0/1` Ready | The readiness probe is failing. Check the path and port in `deployment.yaml` |
| `curl localhost:8080` refused with plain Docker | Missing `-p 8080:8080`, or the app bound to `127.0.0.1` instead of `0.0.0.0` |
| `port-forward` says the port is in use | Pick another local port, for example `kubectl port-forward svc/hello-k8s 8081:80` |
| `kubectl` shows the wrong cluster | `kubectl config current-context`, then `kubectl config use-context kind-kind` |
| First build is very slow | Normal. Dependencies compile once, later builds reuse the cached layer |

## 8. Where to go next

- `Ingress`: route external HTTP traffic to Services by host or path.
- `Secret`: like a ConfigMap but for sensitive data.
- `StatefulSet` and `PersistentVolume`: apps with state, such as databases.
- `Namespace`, `Job` and `CronJob`, `HorizontalPodAutoscaler`.
- `Helm` or `Kustomize` to stop copy-pasting YAML.

## Project layout

```
.
├── Cargo.toml
├── Dockerfile          # multi-stage build
├── .dockerignore
├── src/main.rs         # axum app with /, /healthz and /readyz
└── k8s/
    ├── configmap.yaml
    ├── deployment.yaml
    └── service.yaml
```
