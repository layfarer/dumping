terraform {
    backend "local" {
        path = "terraform.tfstate"
    }
}

# for S3:
#  terraform {
#    backend "s3" {
#      bucket       = "your-unique-tfstate-bucket"
#      key          = "deployment/terraform.tfstate"
#      region       = "ap-southeast-1"
#      encrypt      = true
#      use_lockfile = true
#    }
#  }
