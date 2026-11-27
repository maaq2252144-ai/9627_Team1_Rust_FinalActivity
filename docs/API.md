# Project skeleton

The application handlers are placeholders and do not implement reservations, database access, authentication, or service-to-service calls. The shared contract remains available for the service owners to implement. The gateway currently serves only a health check.

Run from the repository root:

```sh
docker compose up --build
```

- Frontend: <http://localhost:8080>
- Gateway health check: <http://localhost:3000/api/health>

The health endpoint returns `{ "status": "ok" }`. The four gRPC services listen on ports 50051 through 50054 inside the Compose network.
