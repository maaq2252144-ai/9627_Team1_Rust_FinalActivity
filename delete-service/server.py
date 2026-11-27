import logging
import os
from concurrent import futures
import grpc
import reservation_pb2_grpc as pb_grpc

logging.basicConfig(level=logging.INFO)
log = logging.getLogger("delete-service")

class DeleteService(pb_grpc.DeleteServiceServicer):
    pass

def serve():
    port = os.environ.get("GRPC_PORT", "50054")
    server = grpc.server(futures.ThreadPoolExecutor(max_workers=2))
    pb_grpc.add_DeleteServiceServicer_to_server(DeleteService(), server)
    server.add_insecure_port(f"0.0.0.0:{port}")
    server.start()
    log.info("delete-service skeleton listening on %s", port)
    server.wait_for_termination()

if __name__ == "__main__":
    serve()
