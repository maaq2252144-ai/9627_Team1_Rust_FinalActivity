const express = require("express");
const cors = require("cors");
const app = express();
const port = Number(process.env.PORT || 3000);
app.use(cors());
app.use(express.json());
app.get("/api/health", (_req, res) => res.json({ status: "ok" }));
app.listen(port, "0.0.0.0", () => console.log(`Gateway skeleton listening on port ${port}`));
