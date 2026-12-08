import { scan, menuKind } from "../src/content/detect";
import { fillForm, valuesOf } from "../src/content/fill";

(window as any).PrestoDetect = {
  scan: () =>
    scan().map((f) => ({
      kind: f.kind,
      fields: f.fields.map((x) => ({ kind: x.kind, id: x.el.id || x.el.getAttribute("name") || "", menu: menuKind(f, x) })),
    })),
  fill: (payload: any) => {
    let n = 0;
    for (const f of scan()) n += fillForm(f, valuesOf(payload));
    return n;
  },
};
