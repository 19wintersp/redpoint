import { defineConfig } from "vite";
import solid from "vite-plugin-solid";

export default defineConfig({
	build: {
		outDir: "build/",
	},
	envDir: "client/",
	plugins: [solid()],
	publicDir: "public/",
	server: {
		watch: {
			// fix for overzealous watching by Vite creating excessive watch handles
			ignored: ["**/target/**"],
		},
	}
});
