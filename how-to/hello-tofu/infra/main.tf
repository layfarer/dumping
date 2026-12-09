locals {
  # Map of instance name -> host port. e.g. { app-0 = 8080, app-1 = 8081 }
  # Used with for_each so each instance has a STABLE identity (app-0, app-1,...)
  instances = {
    for i in range(var.instance_count) : "app-${i}" => var.base_port + i
  }
}

# Network shared by all containers
resource "docker_network" "main" {
  name = "${var.project}-net"
}

# Build the Rust app image from the Dockerfile in the repo root
resource "docker_image" "app" {
  name = "${var.project}:latest"

  build {
    context    = "${path.module}/.."
    dockerfile = "Dockerfile"
  }

  # Rebuild (and therefore replace containers) when the source changes
  # Without this, tofu cannot see that the code changed
  triggers = {
    source_hash = sha1(join("", [
      filesha1("${path.module}/../src/main.rs"),
      filesha1("${path.module}/../Cargo.toml"),
      filesha1("${path.module}/../Dockerfile"),
    ]))
  }
}

# One container per entry in local.instances
resource "docker_container" "app" {
  for_each = local.instances

  name  = "${var.project}-${each.key}"
  image = docker_image.app.image_id

  env = [
    "GREETING=${var.greeting}",
    "ENVIRONMENT=${var.environment}",
    "INSTANCE=${each.key}",
  ]

  ports {
    internal = 8080
    external = each.value
  }

  networks_advanced {
    name = docker_network.main.name
  }

  restart = "unless-stopped"
}
