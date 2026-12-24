import * as Alchemy from "alchemy";
import * as Cloudflare from "@alchemy.run/cloudflare";
import * as Effect from "effect/Effect";

export default Alchemy.Stack(
  "PersonalSite",
  {
    providers: Cloudflare.providers(),
    state: Alchemy.localState(),
  },
  Effect.gen(function* () {
    const site = yield* Cloudflare.Website.StaticSite("Website", {
      command: "nu build-dist.nu",
      outdir: "dist",
      dev: {
        port: 8791,
        strictPort: true,
      },
      assets: {
        notFoundHandling: "none",
      },
    });

    return { url: site.url };
  }),
);
