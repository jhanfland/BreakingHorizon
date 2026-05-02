import type { Metadata } from "next";
import "./globals.css";

export const metadata: Metadata = {
  title: "Breaking Horizon",
  description: "High-frequency speculative exploitation tool",
};

export default function RootLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  return (
    <html lang="en" className="dark">
      <body className="bg-deep-space text-white font-mono antialiased">
        {children}
      </body>
    </html>
  );
}
