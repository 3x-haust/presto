import type { ProjectRoutes } from "@axolotl/kit";

import { PrestoHome } from "./Home";
import { PrestoSecurity } from "./Security";

export const routes: ProjectRoutes = {
  "": PrestoHome,
  security: PrestoSecurity,
};
