import type { Metadata } from "next";
import "./globals.css";

export const metadata: Metadata = {
  title: "SMCYBER AI",
  description: "Central monitoring and security dashboard",
};

export default function RootLayout({
  children,
}: Readonly<{ children: React.ReactNode }>) {
  return (
    <html lang="en">
      <body>{children}</body>
    </html>
  );
}
