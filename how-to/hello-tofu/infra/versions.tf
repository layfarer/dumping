terraform {
  required_version = ">= 1.8"

  # Providers are plugins that know how to talk to an API (Docker, AWS, ...).
  # `tofu init` downloads them and records exact versions in .terraform.lock.hcl.
  required_providers {
    docker = {
      source  = "kreuzwerker/docker"
      version = "~> 3.0"
    }
  }
}

# Connects to the local Docker daemon.
# If it cannot connect, set DOCKER_HOST (e.g. for Docker Desktop / OrbStack / Colima).
provider "docker" {}
