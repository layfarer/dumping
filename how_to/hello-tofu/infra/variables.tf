# Input vars: the "parameters" of this infrastructure
# Override with: -var, terraform.tfvars, or TF_VAR_<NAME> env vars

variable "project" {
  description = "Prefix for all resource names"
  type        = string
  default     = "hello-tofu"
}

variable "environment" {
  description = "Logical environment name passed to the app"
  type        = string
  default     = "dev"
}

variable "greeting" {
  description = "Greeting text passed to the app via env var"
  type        = string
  default     = "Hello from OpenTofu"
}

variable "instance_count" {
  description = "How many app containers to run"
  type        = number
  default     = 2

  # Validation fails at plan time, before anything is created
  validation {
    condition     = var.instance_count >= 1 && var.instance_count <= 5
    error_message = "instance_count must be between 1 and 5"
  }
}

variable "base_port" {
  description = "Host port of the first instance. The next ones use base_port +1, +2,..."
  type        = number
  default     = 8080
}


