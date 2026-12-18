import { z } from "astro/zod";

/** A title and the text below it. */
export default z.object({ title: z.string(), text: z.string() });
