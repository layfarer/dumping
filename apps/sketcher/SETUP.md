# Setup

The home server runs macOS or Windows. The laptop runs the gateway. Run all commands from the repository root.

## 1. Prerequisites

- Both machines need Docker Desktop and Tailscale, signed in to the same tailnet.
- The home server also needs the native Ollama app.

## 2. Home server

The same compose file works on macOS and Windows.

Find the Tailscale IP of the home server. This guide writes it as `<server-IP>`, so replace it with yours everywhere. If macOS cannot find the `tailscale` command, copy the IP from the Tailscale menu bar icon.

```bash
tailscale ip -4
```

Pull the model. This project always uses `qwen3.5:9b`.

```bash
ollama pull qwen3.5:9b
```

Create a `.env` file.

```
TAILSCALE_IP=<server-IP>
MODEL=qwen3.5:9b
```

Start the service.

```bash
docker compose -f compose.server.yml up -d --build
docker compose -f compose.server.yml logs -f
```

On Windows, allow the port from the tailnet in an administrator PowerShell.

```powershell
New-NetFirewallRule -DisplayName "Sketch gRPC" -Direction Inbound -Protocol TCP -LocalPort 50051 -RemoteAddress 100.64.0.0/10 -Action Allow
```

On macOS, allow incoming connections for Docker if the system asks.

Disable sleep, and set Docker Desktop, Tailscale, and Ollama to start at sign-in.

### Fixing a wordy model

Local models often describe the whole image or explain their answer. Set a strict prompt in the server `.env` and run the `up -d` command again.

```
PROMPT=You will see a white canvas with some black drawing. Guess what it is. Answer with only the name of the object in 1 to 3 words. Do not explain. Do not describe the image. Do not use markdown or punctuation.
```

If the answers are still too long, make the prompt shorter and more direct.

## 3. Laptop

Do the first build at home, because it downloads large images and crates.

Create a `.env` file.

```
GRPC_ADDR=http://<server-IP>:50051
```

Start the gateway and open <http://localhost:3000>.

```bash
docker compose -f compose.laptop.yml up -d --build
docker compose -f compose.laptop.yml logs -f
```

## 4. Verify

Use `curl.exe` instead of `curl` in Windows PowerShell.

```bash
tailscale ping <server-IP>
docker run --rm fullstorydev/grpcurl -plaintext <server-IP>:50051 list
curl -N -H "Content-Type: image/png" --data-binary @test.png http://localhost:3000/recognize
```

The `grpcurl` command should print these three services.

```
grpc.health.v1.Health
grpc.reflection.v1alpha.ServerReflection
recognize.v1.Recognizer
```

## 5. Offline fallback

Build the mock image while you still have internet access.

```bash
docker compose -f compose.laptop.yml --profile mock build
```

Set `GRPC_ADDR=http://inference-mock:50051` in `.env`, then start both containers.

```bash
docker compose -f compose.laptop.yml --profile mock up -d
```

## 6. Cleanup

Run the laptop steps on the laptop and the server steps on the home server.

Laptop. Stop the gateway, remove the images built here, and delete the `.env` file.

```bash
docker compose -f compose.laptop.yml --profile mock down --rmi local --volumes
rm .env
```

Home server. Stop the service, remove its image, and delete the `.env` file.

```bash
docker compose -f compose.server.yml down --rmi local --volumes
rm .env
```

Home server. Remove the model to free disk space.

```bash
ollama rm qwen3.5:9b
```

Windows home server. Remove the firewall rule in an administrator PowerShell.

```powershell
Remove-NetFirewallRule -DisplayName "Sketch gRPC"
```

Optional. Remove unused Docker build cache and dangling images on either machine.

```bash
docker system prune -f
```

## Troubleshooting

| Symptom | Fix |
|---|---|
| The port fails to bind. | Start Tailscale and check the IP in `.env`. |
| The page shows `UNAVAILABLE`. | Check Ollama, the server container, and the firewall rule. |
| The page shows `FAILED_PRECONDITION`. | Run `ollama list` and check that `qwen3.5:9b` is there. Pull it if it is missing. |
| The model ignores the drawing. | Run `ollama show` on the model and look for `vision`. |
| The model gives long answers or explains itself. | Set the strict `PROMPT` from the section "Fixing a wordy model". |
| The first answer is slow. | Send one warm-up request before the demo. |
