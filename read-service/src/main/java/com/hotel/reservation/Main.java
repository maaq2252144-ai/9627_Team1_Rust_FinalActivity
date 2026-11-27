package com.hotel.reservation;

import io.grpc.Server;
import io.grpc.ServerBuilder;
import io.grpc.Status;
import io.grpc.stub.StreamObserver;

public class Main {
    static class ReadServiceImpl extends ReadServiceGrpc.ReadServiceImplBase {
        @Override
        public void getReservation(GetReservationRequest request,
                                   StreamObserver<GetReservationResponse> responseObserver) {
            responseObserver.onError(Status.UNIMPLEMENTED
                    .withDescription("read service skeleton")
                    .asRuntimeException());
        }

        @Override
        public void listReservations(ListReservationsRequest request,
                                     StreamObserver<ListReservationsResponse> responseObserver) {
            responseObserver.onError(Status.UNIMPLEMENTED
                    .withDescription("read service skeleton")
                    .asRuntimeException());
        }
    }

    public static void main(String[] args) throws Exception {
        int port = Integer.parseInt(System.getenv().getOrDefault("GRPC_PORT", "50052"));
        Server server = ServerBuilder.forPort(port).addService(new ReadServiceImpl()).build().start();
        System.out.println("read-service skeleton listening on " + port);
        Runtime.getRuntime().addShutdownHook(new Thread(server::shutdown));
        server.awaitTermination();
    }
}
