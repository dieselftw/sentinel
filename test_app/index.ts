import { Hono } from "hono";

const app = new Hono();

app.get("/", (c) => c.text("You got to the app!"));

export default app;