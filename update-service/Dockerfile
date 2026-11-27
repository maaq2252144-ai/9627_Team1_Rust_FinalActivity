# =====================================================================
# Update service - Node.js (@grpc/grpc-js + @grpc/proto-loader)
# Build context: PROJECT ROOT (so the shared proto/ folder is reachable)
# Entry file: update-service/server.js
# The service loads the proto at runtime from ./proto/reservation.proto
# =====================================================================
FROM node:20-alpine
WORKDIR /app

# Install dependencies first so they are cached between rebuilds
COPY update-service/package*.json ./
RUN npm install --omit=dev

# Then add the code and the shared proto
COPY update-service/ ./
COPY proto/ ./proto/

ENV NODE_ENV=production
USER node
EXPOSE 50053

# IMPORTANT: bind to 0.0.0.0:50053, not localhost
CMD ["node", "server.js"]
