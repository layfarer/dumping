FROM python:3.12-slim
COPY --from=ghcr.io/astral-sh/uv:latest /uv /bin/uv
WORKDIR /app
ENV PYTHONUNBUFFERED=1 UV_PYTHON_DOWNLOADS=never PATH="/app/.venv/bin:$PATH"

# Install the dependencies first so that Docker can cache this layer.
# The lock file is used when it exists.
COPY inference/pyproject.toml inference/uv.lock* ./
RUN uv sync --no-dev

COPY proto ./proto
COPY inference/ .
# Generate the gRPC code at build time.
RUN python -m grpc_tools.protoc -I proto --python_out=. --grpc_python_out=. proto/recognize.proto
CMD ["python", "server.py"]
