import { useQuery } from "@connectrpc/connect-query";

import { Button } from "@/components/ui/button";
import { SortingService } from "@/gen/sorting/v1/sorting_pb";

export function AppStateGuard({ children }: { children: React.ReactNode }) {
  const getState = SortingService.method.getState;

  const { data, isError, error, refetch } = useQuery(
    getState,
    {},
    { staleTime: Infinity },
  );

  if (!data?.cameraSettings) {
    if (isError) {
      return (
        <div>
          Lost connection to the server: {error.message}
          <Button onClick={() => void refetch()}>Retry</Button>
        </div>
      );
    }
    return <div>Загрузка...</div>;
  }

  return <>{children}</>;
}
