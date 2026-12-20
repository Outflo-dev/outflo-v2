import type { NextConfig } from "next";

const nextConfig: NextConfig = {
  outputFileTracingIncludes: {
    "/receiving": ["./receiving/target/release/receiving"],
    "/receiving/**": ["./receiving/target/release/receiving"],
  },
};

export default nextConfig;
