import type { Metadata } from "next";
import { Inter, JetBrains_Mono } from "next/font/google";
import "./globals.css";

const inter = Inter({
  variable: "--font-inter",
  subsets: ["latin"],
  display: "swap",
});

const jetbrainsMono = JetBrains_Mono({
  variable: "--font-jetbrains",
  subsets: ["latin"],
  display: "swap",
});

const description =
  "An htop-style Linux process and system monitor written in Rust with Ratatui. Understandable on first launch, fast, and safe. Free and open source.";

export const metadata: Metadata = {
  metadataBase: new URL("https://vartmor.github.io/RataPulse"),
  title: "RataPulse — your system's pulse, right in the terminal",
  description,
  openGraph: {
    title: "RataPulse — your system's pulse, right in the terminal",
    description,
    type: "website",
  },
  twitter: { card: "summary_large_image" },
};

export default function RootLayout({
  children,
}: Readonly<{ children: React.ReactNode }>) {
  return (
    <html
      lang="en"
      className={`${inter.variable} ${jetbrainsMono.variable} h-full antialiased`}
    >
      <body className="flex min-h-full flex-col font-sans">{children}</body>
    </html>
  );
}
