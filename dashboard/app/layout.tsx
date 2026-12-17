import type { Metadata } from "next";
import "./globals.css";

export const metadata: Metadata = {
  title: "SM_CYBER SENTINEL",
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
