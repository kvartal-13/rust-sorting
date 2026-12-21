import { createClient } from "@connectrpc/connect";
import { createGrpcWebTransport } from "@connectrpc/connect-web";

import { SortingService } from "../gen/sorting/v1/sorting_pb";

import { loggerInterceptor } from "./logger";

export const transport = createGrpcWebTransport({
  baseUrl: "http://127.0.0.1:50051",
  interceptors: import.meta.env.DEV ? [loggerInterceptor] : [],
});

export const grpc = createClient(SortingService, transport);
