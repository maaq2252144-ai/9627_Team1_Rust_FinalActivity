# =====================================================================
# API Gateway - Node.js + Express
# Build context: PROJECT ROOT (so the shared proto/ folder is reachable)
# Entry file: gateway/server.js
# Service addresses come from environment variables set in compose.yaml:
#   CREATE_SERVICE_ADDR, READ_SERVICE_ADDR,
#   UPDATE_SERVICE_ADDR, DELETE_SERVICE_ADDR (e.g. create-service:50051)
# =====================================================================
FROM node:20-alpine
WORKDIR /app

# Install dependencies first so they are cached between rebuilds
COPY gateway/package*.json ./
RUN npm install --omit=dev

# Then add the code and the shared proto
COPY gateway/ ./
COPY proto/ ./proto/

ENV NODE_ENV=production
USER node
EXPOSE 3000

CMD ["node", "server.js"]
