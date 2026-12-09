# Outputs: values printed after apply and readable with `tofu output`

output "urls" {
  description = "URL of each running instance"
  value = {
    for name, port in local.instances : name => "http://localhost:${port}"
  }
}

output "image_id" {
  description = "ID of the built image"
  value       = docker_image.app.image_id
}
