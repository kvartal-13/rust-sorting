import { useQuery } from "@connectrpc/connect-query";

import { SortingService } from "@/gen/sorting/v1/sorting_pb";

export function useAppState() {
  const getState = SortingService.method.getState;
  const { data } = useQuery(getState, {}, { staleTime: Infinity });

  if (!data?.cameraSettings) {
    throw new Error("useAppState вызван вне AppStateGuard");
  }

  return {
    ...data,
    cameraSettings: data.cameraSettings,
  };
}
