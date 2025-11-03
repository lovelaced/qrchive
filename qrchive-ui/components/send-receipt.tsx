'use client';

import { useState, useEffect } from 'react';
import { useAccount } from 'wagmi';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Badge } from '@/components/ui/badge';
import { useSendWithReceipt, useReceiptCount } from '@/lib/contract';
import { Loader2, CheckCircle2, AlertCircle } from 'lucide-react';
import { motion, AnimatePresence } from 'framer-motion';

const STYLES = [
  { value: 0, name: 'Business', description: 'Official document style' },
  { value: 1, name: 'Minimal', description: 'Clean and simple' },
  { value: 2, name: 'Organic', description: 'Flowing and natural' },
  { value: 3, name: 'Technical', description: 'Modern and digital' },
];

interface SendReceiptProps {
  onReceiptCreated?: (receiptId: bigint) => void;
}

export function SendReceipt({ onReceiptCreated }: SendReceiptProps) {
  const { address, isConnected } = useAccount();
  const [recipient, setRecipient] = useState('');
  const [amount, setAmount] = useState('');
  const [selectedStyle, setSelectedStyle] = useState(0);
  const [createdReceiptId, setCreatedReceiptId] = useState<bigint | null>(null);

  const { sendWithReceipt, isPending, isConfirming, isConfirmed, error, hash } = useSendWithReceipt();
  const { data: receiptCount, refetch: refetchCount } = useReceiptCount();

  console.log('Current receipt count:', receiptCount?.toString());

  const handleSend = () => {
    if (!recipient || !amount) return;
    setCreatedReceiptId(null);
    sendWithReceipt(recipient as `0x${string}`, selectedStyle, amount);
  };

  // When transaction confirms, get the new receipt ID
  useEffect(() => {
    console.log('Transaction state:', { isConfirmed, receiptCount: receiptCount?.toString(), hash });
    if (isConfirmed) {
      // Refetch count after confirmation
      refetchCount().then((result) => {
        console.log('Refetched count:', result.data?.toString());
        const count = result.data as bigint | undefined;
        if (count && count > 0n) {
          const newReceiptId = count - 1n;
          console.log('New receipt created with ID:', newReceiptId.toString());
          setCreatedReceiptId(newReceiptId);
          onReceiptCreated?.(newReceiptId);
          // Reset form
          setRecipient('');
          setAmount('');
        }
      });
    }
  }, [isConfirmed, hash, refetchCount, onReceiptCreated]);

  const isValidAddress = recipient.startsWith('0x') && recipient.length === 42;
  const isValidAmount = parseFloat(amount) > 0;
  const canSend = isConnected && isValidAddress && isValidAmount && !isPending && !isConfirming;

  return (
    <Card className="w-full max-w-md">
      <CardHeader>
        <CardTitle className="text-2xl">Send Transfer</CardTitle>
        <CardDescription>
          Send PAS and receive a permanent, verifiable receipt
        </CardDescription>
      </CardHeader>
      <CardContent className="space-y-6">
        {/* Recipient Input */}
        <div className="space-y-2">
          <Label htmlFor="recipient">Recipient Address</Label>
          <Input
            id="recipient"
            placeholder="0x..."
            value={recipient}
            onChange={(e) => setRecipient(e.target.value)}
            className="font-mono text-sm"
            disabled={isPending || isConfirming}
          />
          {recipient && !isValidAddress && (
            <p className="text-sm text-destructive">Invalid address format</p>
          )}
        </div>

        {/* Amount Input */}
        <div className="space-y-2">
          <Label htmlFor="amount">Amount (PAS)</Label>
          <Input
            id="amount"
            type="number"
            step="0.001"
            min="0"
            placeholder="1.0"
            value={amount}
            onChange={(e) => setAmount(e.target.value)}
            disabled={isPending || isConfirming}
          />
        </div>

        {/* Receipt Style Selector */}
        <div className="space-y-3">
          <Label>Receipt Style</Label>
          <div className="grid grid-cols-2 gap-3">
            {STYLES.map((style) => (
              <button
                key={style.value}
                onClick={() => setSelectedStyle(style.value)}
                disabled={isPending || isConfirming}
                className={`p-4 rounded-lg border-2 text-left transition-all ${
                  selectedStyle === style.value
                    ? 'border-primary bg-primary/5 shadow-sm'
                    : 'border-border hover:border-primary/50 hover:bg-accent'
                } disabled:opacity-50 disabled:cursor-not-allowed`}
              >
                <div className="font-semibold text-sm">{style.name}</div>
                <div className="text-xs text-muted-foreground mt-1">{style.description}</div>
              </button>
            ))}
          </div>
        </div>

        {/* Transaction Status */}
        <AnimatePresence mode="wait">
          {error && (
            <motion.div
              initial={{ opacity: 0, y: -10 }}
              animate={{ opacity: 1, y: 0 }}
              exit={{ opacity: 0, y: -10 }}
              className="p-4 rounded-lg bg-destructive/10 border border-destructive/20"
            >
              <div className="flex items-center gap-2 text-destructive">
                <AlertCircle className="w-4 h-4" />
                <span className="text-sm font-medium">Transaction failed</span>
              </div>
              <p className="text-sm text-muted-foreground mt-1">
                {error.message}
              </p>
            </motion.div>
          )}

          {isConfirmed && hash && (
            <motion.div
              initial={{ opacity: 0, scale: 0.95 }}
              animate={{ opacity: 1, scale: 1 }}
              className="p-4 rounded-lg bg-success/10 border border-success/20"
            >
              <div className="flex items-center gap-2 text-success">
                <CheckCircle2 className="w-5 h-5" />
                <span className="font-semibold">Transfer verified</span>
              </div>
              <p className="text-sm text-muted-foreground mt-1">
                Receipt created and stored on-chain
              </p>
              <a
                href={`${process.env.NEXT_PUBLIC_BLOCK_EXPLORER}/tx/${hash}`}
                target="_blank"
                rel="noopener noreferrer"
                className="text-sm text-primary hover:underline mt-2 inline-block"
              >
                View on BlockScout →
              </a>
            </motion.div>
          )}
        </AnimatePresence>

        {/* Send Button */}
        <Button
          onClick={handleSend}
          disabled={!canSend}
          className="w-full h-12 text-base font-semibold"
          size="lg"
        >
          {isPending || isConfirming ? (
            <>
              <Loader2 className="w-4 h-4 mr-2 animate-spin" />
              {isPending ? 'Confirm in wallet...' : 'Processing transfer...'}
            </>
          ) : isConfirmed ? (
            <>
              <CheckCircle2 className="w-4 h-4 mr-2" />
              Success!
            </>
          ) : !isConnected ? (
            'Connect Wallet'
          ) : (
            'Send Transfer'
          )}
        </Button>

        {isConfirming && (
          <div className="text-center">
            <p className="text-sm text-muted-foreground">
              Waiting for confirmation...
            </p>
            {hash && (
              <p className="text-xs text-muted-foreground font-mono mt-1">
                {hash.slice(0, 10)}...{hash.slice(-8)}
              </p>
            )}
          </div>
        )}
      </CardContent>
    </Card>
  );
}
