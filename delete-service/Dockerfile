# =====================================================================
# Delete service - Python (grpcio)
# Build context: PROJECT ROOT (so the shared proto/ folder is reachable)
# Entry file: delete-service/server.py
# requirements.txt needs at least: grpcio, grpcio-tools, plus your DB driver
# (e.g. redis). Stubs (reservation_pb2*.py) are generated at build time,
# so do NOT commit them.
# =====================================================================
FROM python:3.12-slim
WORKDIR /app

ENV PYTHONUNBUFFERED=1 \
    PYTHONDONTWRITEBYTECODE=1

# Install dependencies first so they are cached between rebuilds
COPY delete-service/requirements.txt ./
RUN pip install --no-cache-dir -r requirements.txt

# Then add the code and generate the gRPC stubs
COPY delete-service/ ./
COPY proto/ ./proto/
RUN python -m grpc_tools.protoc -I proto \
        --python_out=. --grpc_python_out=. \
        proto/reservation.proto

RUN useradd --system --no-create-home appuser
USER appuser
EXPOSE 50054

# IMPORTANT: bind to 0.0.0.0:50054 (use '[::]' or '0.0.0.0')
CMD ["python", "server.py"]
