import { createClient } from "@connectrpc/connect";
import { createGrpcWebTransport } from "@connectrpc/connect-web";

import { SortingService } from "../gen/sorting/v1/sorting_pb";

export const transport = createGrpcWebTransport({
  baseUrl: "http://127.0.0.1:50051",
});

export const grpc = createClient(SortingService, transport);
