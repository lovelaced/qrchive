'use client';

import { useState } from 'react';
import { CustomConnectButton } from '@/components/custom-connect-button';
import { SendReceipt } from '@/components/send-receipt';
import { ReceiptViewer } from '@/components/receipt-viewer';
import { ReceiptGallery } from '@/components/receipt-gallery';
import { Button } from '@/components/ui/button';
import { ArrowLeft } from 'lucide-react';
import { motion } from 'framer-motion';

export default function Home() {
  const [selectedReceipt, setSelectedReceipt] = useState<bigint | null>(null);

  return (
    <div className="min-h-screen bg-gradient-to-br from-background via-background to-muted/20">
      {/* Header */}
      <header className="border-b border-border/40 backdrop-blur-sm bg-background/80 sticky top-0 z-50">
        <div className="container mx-auto px-4 py-4">
          <div className="flex items-center justify-between">
            <div className="flex items-center gap-3">
              <div className="w-10 h-10 rounded-lg bg-gradient-to-br from-primary to-primary/60 flex items-center justify-center">
                <svg className="w-6 h-6 text-primary-foreground" viewBox="0 0 24 24" fill="currentColor">
                  {/* QR code pattern with position markers */}
                  <rect x="3" y="3" width="7" height="7" rx="1" />
                  <rect x="5" y="5" width="3" height="3" fill="var(--color-primary)" />
                  <rect x="14" y="3" width="7" height="7" rx="1" />
                  <rect x="16" y="5" width="3" height="3" fill="var(--color-primary)" />
                  <rect x="3" y="14" width="7" height="7" rx="1" />
                  <rect x="5" y="16" width="3" height="3" fill="var(--color-primary)" />
                  {/* Data modules */}
                  <rect x="14" y="14" width="2" height="2" />
                  <rect x="17" y="14" width="2" height="2" />
                  <rect x="14" y="17" width="2" height="2" />
                  <rect x="19" y="17" width="2" height="2" />
                  <rect x="12" y="5" width="1" height="1" />
                  <rect x="12" y="7" width="1" height="1" />
                  <rect x="5" y="12" width="1" height="1" />
                  <rect x="7" y="12" width="1" height="1" />
                </svg>
              </div>
              <div>
                <h1 className="text-xl font-bold">qrchive</h1>
                <p className="text-xs text-muted-foreground">Verified Transfer Receipts</p>
              </div>
            </div>
            <CustomConnectButton />
          </div>
        </div>
      </header>

      {/* Main Content */}
      <main className="container mx-auto px-4 py-8 lg:py-12">
        {selectedReceipt !== null ? (
          /* Receipt Detail View */
          <div>
            <Button
              variant="ghost"
              className="mb-6"
              onClick={() => setSelectedReceipt(null)}
            >
              <ArrowLeft className="w-4 h-4 mr-2" />
              Back to Gallery
            </Button>
            <ReceiptViewer receiptId={selectedReceipt} />
          </div>
        ) : (
          /* Home View */
          <div className="space-y-12">
            {/* Hero Section */}
            <motion.div
              initial={{ opacity: 0, y: 20 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.5 }}
              className="text-center max-w-3xl mx-auto"
            >
              <h2 className="text-4xl lg:text-5xl font-bold mb-4 bg-clip-text text-transparent bg-gradient-to-r from-foreground to-foreground/70">
                Verified blockchain transfers with permanent receipts
              </h2>
              <p className="text-lg text-muted-foreground">
                Send value on Polkadot and receive an immutable, verifiable receipt stored on-chain.
                Each receipt includes transaction details and a scannable QR code for instant verification.
              </p>
            </motion.div>

            {/* Send Form */}
            <motion.div
              initial={{ opacity: 0, y: 20 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.5, delay: 0.1 }}
              className="flex justify-center"
            >
              <SendReceipt onReceiptCreated={(id) => setSelectedReceipt(id)} />
            </motion.div>

            {/* Recent Receipts */}
            <motion.section
              initial={{ opacity: 0, y: 20 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.5, delay: 0.2 }}
              className="space-y-6"
            >
              <div className="flex items-center justify-between">
                <div>
                  <h3 className="text-2xl font-bold">Recent Receipts</h3>
                  <p className="text-sm text-muted-foreground mt-1">
                    Latest verified transactions with permanent proof
                  </p>
                </div>
              </div>

              <ReceiptGallery onSelectReceipt={setSelectedReceipt} limit={8} />
            </motion.section>

            {/* Features */}
            <motion.section
              initial={{ opacity: 0 }}
              animate={{ opacity: 1 }}
              transition={{ duration: 0.5, delay: 0.3 }}
              className="grid grid-cols-1 md:grid-cols-3 gap-6 pt-12"
            >
              <div className="text-center p-6">
                <div className="w-12 h-12 rounded-full bg-primary/10 flex items-center justify-center mx-auto mb-4">
                  <svg className="w-6 h-6 text-primary" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
                    <path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z" />
                  </svg>
                </div>
                <h4 className="font-semibold mb-2">Immutable Proof</h4>
                <p className="text-sm text-muted-foreground">
                  Receipts stored permanently on-chain, cannot be altered or deleted
                </p>
              </div>

              <div className="text-center p-6">
                <div className="w-12 h-12 rounded-full bg-primary/10 flex items-center justify-center mx-auto mb-4">
                  <svg className="w-6 h-6 text-primary" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
                    <rect x="3" y="3" width="18" height="18" rx="2" />
                    <path d="M7 7h.01M17 7h.01M17 17h.01M7 17h.01" />
                  </svg>
                </div>
                <h4 className="font-semibold mb-2">Instant Verification</h4>
                <p className="text-sm text-muted-foreground">
                  Scan QR code to verify transaction on block explorer
                </p>
              </div>

              <div className="text-center p-6">
                <div className="w-12 h-12 rounded-full bg-primary/10 flex items-center justify-center mx-auto mb-4">
                  <svg className="w-6 h-6 text-primary" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
                    <path d="M9 12l2 2 4-4m6 2a9 9 0 11-18 0 9 9 0 0118 0z" />
                  </svg>
                </div>
                <h4 className="font-semibold mb-2">Verified Transfers</h4>
                <p className="text-sm text-muted-foreground">
                  Every transfer includes cryptographic proof and timestamp
                </p>
              </div>
            </motion.section>
          </div>
        )}
      </main>

      {/* Footer */}
      <footer className="border-t border-border/40 mt-20">
        <div className="container mx-auto px-4 py-8">
          <div className="flex flex-col md:flex-row items-center justify-between gap-4">
            <p className="text-sm text-muted-foreground">
              qrchive - Verified receipts on Polkadot Hub TestNet
            </p>
            <div className="flex gap-6 text-sm">
              <a href={process.env.NEXT_PUBLIC_BLOCK_EXPLORER} target="_blank" rel="noopener noreferrer" className="text-muted-foreground hover:text-foreground transition-colors">
                Explorer
              </a>
              <a href="https://docs.polkadot.com" target="_blank" rel="noopener noreferrer" className="text-muted-foreground hover:text-foreground transition-colors">
                Documentation
              </a>
            </div>
          </div>
        </div>
      </footer>
    </div>
  );
}
