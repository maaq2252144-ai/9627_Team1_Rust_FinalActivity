const grpc = require("@grpc/grpc-js");
const protoLoader = require("@grpc/proto-loader");
const path = require("path");
const definition = protoLoader.loadSync(path.join(__dirname, "proto", "reservation.proto"), {
  keepCase: false, longs: String, defaults: true, oneofs: true,
});
const hotel = grpc.loadPackageDefinition(definition).hotel;
const port = process.env.GRPC_PORT || "50053";
const unimplemented = (_call, callback) => callback({ code: grpc.status.UNIMPLEMENTED, details: "update service skeleton" });
const server = new grpc.Server();
server.addService(hotel.UpdateService.service, { UpdateReservation: unimplemented });
server.bindAsync(`0.0.0.0:${port}`, grpc.ServerCredentials.createInsecure(), (error, boundPort) => {
  if (error) { console.error("Failed to start update-service:", error); process.exit(1); }
  console.log(`update-service skeleton listening on ${boundPort}`);
});
