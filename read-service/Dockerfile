# =====================================================================
# Read service - Java (Maven + protobuf-maven-plugin + grpc-java)
# Build context: PROJECT ROOT (so the shared proto/ folder is reachable)
#
# Your read-service/pom.xml must:
#   1. compile .proto files from src/main/proto (protobuf-maven-plugin)
#   2. package a RUNNABLE jar (maven-shade-plugin or maven-assembly-plugin)
#   3. set <finalName>app</finalName> inside <build> so the jar is app.jar
# =====================================================================

# ---- Stage 1: build ----
FROM maven:3.9-eclipse-temurin-21 AS build
WORKDIR /app

# Download dependencies first so they are cached between rebuilds
COPY read-service/pom.xml ./
# This step is only a cache optimization, so a failure here must not stop the build
RUN mvn -q -B dependency:go-offline || true

# Then add the code and the shared proto, and build
COPY read-service/src ./src
COPY proto/ ./src/main/proto/
RUN mvn -q -B package -DskipTests

# ---- Stage 2: small runtime image ----
FROM eclipse-temurin:21-jre
WORKDIR /app
RUN useradd --system --no-create-home appuser
COPY --from=build /app/target/app.jar ./app.jar

USER appuser
EXPOSE 50052

# IMPORTANT: bind the gRPC server to 0.0.0.0 (ServerBuilder.forPort(50052) does this by default)
CMD ["java", "-jar", "app.jar"]
