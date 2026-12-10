# externals/astrowind/components/common/Metadata.astro

## Option 1

`````json
{"printWidth":80,"astro":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -71,14 +71,17 @@
 
 const mergedTwitter = merge(
   {
     card: (adaptedOg?.images?.length ? "summary_large_image" : "summary") as
-      "summary_large_image" | "summary",
+      | "summary_large_image"
+      | "summary",
   },
   METADATA?.twitter
     ? {
         card: METADATA.twitter.cardType as
-          "summary_large_image" | "summary" | undefined,
+          | "summary_large_image"
+          | "summary"
+          | undefined,
         site: METADATA.twitter.site,
         creator: METADATA.twitter.handle,
       }
     : {},

`````

### Actual (oxfmt)

`````astro
---
import merge from "lodash.merge";
import { SEO } from "astro-seo";

import type { SEOProps } from "astro-seo";

import { SITE, METADATA, I18N } from "astrowind:config";
import type { MetaData, MetaDataOpenGraph } from "~/types";
import { getCanonical } from "~/utils/permalinks";

import { adaptOpenGraphImages } from "~/utils/images";

export interface Props extends MetaData {
  dontUseTitleTemplate?: boolean;
}

const {
  title,
  ignoreTitleTemplate = false,
  canonical = String(getCanonical(String(Astro.url.pathname))),
  robots = {},
  description,
  openGraph = {},
  twitter = {},
} = Astro.props;

const mergedOg: MetaDataOpenGraph = merge(
  {
    url: canonical,
    siteName: SITE?.name,
    images: [],
    locale: I18N?.language || "en",
    type: "website",
  },
  METADATA?.openGraph,
  { url: canonical, ...openGraph },
);

const adaptedOg = await adaptOpenGraphImages(mergedOg, Astro.site);

const firstImage = adaptedOg?.images?.[0];

function buildOpenGraph(
  og: MetaDataOpenGraph,
): SEOProps["openGraph"] | undefined {
  if (!og) return undefined;

  const imageUrl = firstImage?.url || "";
  if (!imageUrl) return undefined;

  return {
    basic: {
      title: title || METADATA?.title?.default || "",
      type: og.type || "website",
      image: imageUrl,
      url: og.url,
    },
    optional: {
      description: description || METADATA?.description,
      locale: og.locale,
      siteName: og.siteName,
    },
    image: {
      url: imageUrl,
      width: firstImage?.width,
      height: firstImage?.height,
      alt: title || METADATA?.title?.default || "",
    },
  };
}

const mergedTwitter = merge(
  {
    card: (adaptedOg?.images?.length ? "summary_large_image" : "summary") as
      | "summary_large_image"
      | "summary",
  },
  METADATA?.twitter
    ? {
        card: METADATA.twitter.cardType as
          | "summary_large_image"
          | "summary"
          | undefined,
        site: METADATA.twitter.site,
        creator: METADATA.twitter.handle,
      }
    : {},
  twitter
    ? {
        card: twitter.cardType as "summary_large_image" | "summary" | undefined,
        site: twitter.site,
        creator: twitter.handle,
      }
    : {},
);

const seoProps: SEOProps = {
  title: title || METADATA?.title?.default || "",
  titleTemplate: ignoreTitleTemplate ? "%s" : METADATA?.title?.template || "%s",
  canonical: canonical,
  noindex:
    typeof robots?.index !== "undefined"
      ? !robots.index
      : typeof METADATA?.robots?.index !== "undefined"
        ? !METADATA.robots.index
        : true,
  nofollow:
    typeof robots?.follow !== "undefined"
      ? !robots.follow
      : typeof METADATA?.robots?.follow !== "undefined"
        ? !METADATA.robots.follow
        : true,
  description: description || METADATA?.description,
  openGraph: buildOpenGraph(adaptedOg),
  twitter: mergedTwitter,
  surpressWarnings: true,
};
---

<SEO {...seoProps} />

`````

### Expected (prettier)

`````astro
---
import merge from "lodash.merge";
import { SEO } from "astro-seo";

import type { SEOProps } from "astro-seo";

import { SITE, METADATA, I18N } from "astrowind:config";
import type { MetaData, MetaDataOpenGraph } from "~/types";
import { getCanonical } from "~/utils/permalinks";

import { adaptOpenGraphImages } from "~/utils/images";

export interface Props extends MetaData {
  dontUseTitleTemplate?: boolean;
}

const {
  title,
  ignoreTitleTemplate = false,
  canonical = String(getCanonical(String(Astro.url.pathname))),
  robots = {},
  description,
  openGraph = {},
  twitter = {},
} = Astro.props;

const mergedOg: MetaDataOpenGraph = merge(
  {
    url: canonical,
    siteName: SITE?.name,
    images: [],
    locale: I18N?.language || "en",
    type: "website",
  },
  METADATA?.openGraph,
  { url: canonical, ...openGraph },
);

const adaptedOg = await adaptOpenGraphImages(mergedOg, Astro.site);

const firstImage = adaptedOg?.images?.[0];

function buildOpenGraph(
  og: MetaDataOpenGraph,
): SEOProps["openGraph"] | undefined {
  if (!og) return undefined;

  const imageUrl = firstImage?.url || "";
  if (!imageUrl) return undefined;

  return {
    basic: {
      title: title || METADATA?.title?.default || "",
      type: og.type || "website",
      image: imageUrl,
      url: og.url,
    },
    optional: {
      description: description || METADATA?.description,
      locale: og.locale,
      siteName: og.siteName,
    },
    image: {
      url: imageUrl,
      width: firstImage?.width,
      height: firstImage?.height,
      alt: title || METADATA?.title?.default || "",
    },
  };
}

const mergedTwitter = merge(
  {
    card: (adaptedOg?.images?.length ? "summary_large_image" : "summary") as
      "summary_large_image" | "summary",
  },
  METADATA?.twitter
    ? {
        card: METADATA.twitter.cardType as
          "summary_large_image" | "summary" | undefined,
        site: METADATA.twitter.site,
        creator: METADATA.twitter.handle,
      }
    : {},
  twitter
    ? {
        card: twitter.cardType as "summary_large_image" | "summary" | undefined,
        site: twitter.site,
        creator: twitter.handle,
      }
    : {},
);

const seoProps: SEOProps = {
  title: title || METADATA?.title?.default || "",
  titleTemplate: ignoreTitleTemplate ? "%s" : METADATA?.title?.template || "%s",
  canonical: canonical,
  noindex:
    typeof robots?.index !== "undefined"
      ? !robots.index
      : typeof METADATA?.robots?.index !== "undefined"
        ? !METADATA.robots.index
        : true,
  nofollow:
    typeof robots?.follow !== "undefined"
      ? !robots.follow
      : typeof METADATA?.robots?.follow !== "undefined"
        ? !METADATA.robots.follow
        : true,
  description: description || METADATA?.description,
  openGraph: buildOpenGraph(adaptedOg),
  twitter: mergedTwitter,
  surpressWarnings: true,
};
---

<SEO {...seoProps} />

`````
