resource "aws_security_group" "alb-security-group" {
  name_prefix = "to-do-LB-"
  description = "ALB: HTTP/HTTPS from the internet"
  vpc_id      = data.aws_vpc.default.id

  ingress {
    description = "http (redirected to https)"
    from_port   = 80
    to_port     = 80
    protocol    = "tcp"
    cidr_blocks = ["0.0.0.0/0"]
  }
  ingress {
    description = "https"
    from_port   = 443
    to_port     = 443
    protocol    = "tcp"
    cidr_blocks = ["0.0.0.0/0"]
  }
  egress {
    from_port   = 0
    to_port     = 0
    protocol    = "-1"
    cidr_blocks = ["0.0.0.0/0"]
  }
  tags = { Name = "to-do-alb-sg" }
  lifecycle { create_before_destroy = true }
}

resource "aws_security_group" "webserver-security-group" {
  name_prefix = "to-do-App-"
  description = "Web server: port 80 from the ALB only, SSH from ssh_cidr only"
  vpc_id      = data.aws_vpc.default.id

  ingress {
    description     = "http from the ALB"
    from_port       = 80
    to_port         = 80
    protocol        = "tcp"
    security_groups = [aws_security_group.alb-security-group.id]
  }
  ingress {
    description = "SSH from my IP only"
    from_port   = 22
    to_port     = 22
    protocol    = "tcp"
    cidr_blocks = [var.ssh_cidr]
  }
  egress {
    from_port   = 0
    to_port     = 0
    protocol    = "-1"
    cidr_blocks = ["0.0.0.0/0"]
  }
  tags = { Name = "to-do-webserver-sg" }
  lifecycle { create_before_destroy = true }
}
