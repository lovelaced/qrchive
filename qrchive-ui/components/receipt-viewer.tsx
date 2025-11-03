'use client';

import { useReceipt, useReceiptData } from '@/lib/contract';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Button } from '@/components/ui/button';
import { Badge } from '@/components/ui/badge';
import { Download, ExternalLink, Loader2 } from 'lucide-react';
import { motion } from 'framer-motion';

interface ReceiptViewerProps {
  receiptId: bigint;
}

const STYLE_NAMES = ['Business', 'Minimal', 'Organic', 'Technical'];

export function ReceiptViewer({ receiptId }: ReceiptViewerProps) {
  const { data: svg, isLoading: svgLoading, error: svgError } = useReceipt(receiptId);
  const { data: receiptData, isLoading: dataLoading, error: dataError } = useReceiptData(receiptId);

  console.log('ReceiptViewer state:', {
    receiptId: receiptId.toString(),
    svgLoading,
    dataLoading,
    hasSvg: !!svg,
    hasData: !!receiptData,
    svgError,
    dataError,
  });

  const handleDownload = () => {
    if (!svg) return;
    const blob = new Blob([svg as string], { type: 'image/svg+xml' });
    const url = URL.createObjectURL(blob);
    const link = document.createElement('a');
    link.href = url;
    link.download = `receipt-${receiptId}.svg`;
    document.body.appendChild(link);
    link.click();
    document.body.removeChild(link);
    URL.revokeObjectURL(url);
  };

  if (svgLoading || dataLoading) {
    return (
      <Card className="w-full max-w-2xl mx-auto p-8">
        <div className="flex flex-col items-center justify-center py-12">
          <Loader2 className="w-8 h-8 animate-spin text-primary mb-4" />
          <p className="text-muted-foreground">Loading receipt...</p>
        </div>
      </Card>
    );
  }

  if (!svg || !receiptData) {
    return (
      <Card className="w-full max-w-2xl mx-auto p-8">
        <div className="text-center py-12">
          <p className="text-muted-foreground">Receipt not found</p>
        </div>
      </Card>
    );
  }

  const data = receiptData as any;
  console.log('receiptData structure:', data);

  const from = data[0] || data.from;
  const to = data[1] || data.to;
  const value = data[2] || data.value;
  const timestamp = data[3] || data.timestamp;
  const style = data[4] || data.style;
  const blockNumber = data[5] || data.blockNumber;

  return (
    <motion.div
      initial={{ opacity: 0, y: 20 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.3 }}
      className="w-full max-w-2xl mx-auto"
    >
      {/* Receipt Header */}
      <div className="mb-6 flex items-center justify-between">
        <div>
          <h2 className="text-2xl font-bold">Receipt #{receiptId.toString()}</h2>
          <div className="flex items-center gap-2 mt-2">
            <Badge variant="outline">{STYLE_NAMES[style]}</Badge>
            <span className="text-sm text-muted-foreground">
              {new Date(Number(timestamp) * 1000).toLocaleString()}
            </span>
          </div>
        </div>
        <div className="flex gap-2">
          <Button variant="outline" size="icon" onClick={handleDownload} title="Download SVG">
            <Download className="w-4 h-4" />
          </Button>
          <Button
            variant="outline"
            size="icon"
            asChild
            title="View on BlockScout"
          >
            <a
              href={`${process.env.NEXT_PUBLIC_BLOCK_EXPLORER}/address/${from}`}
              target="_blank"
              rel="noopener noreferrer"
            >
              <ExternalLink className="w-4 h-4" />
            </a>
          </Button>
        </div>
      </div>

      {/* SVG Display */}
      <Card className="overflow-hidden">
        <div
          className="w-full aspect-[3/2] bg-gradient-to-br from-background to-muted/30"
          dangerouslySetInnerHTML={{ __html: svg as string }}
        />
      </Card>

      {/* Receipt Details */}
      <Card className="mt-6">
        <CardHeader>
          <CardTitle className="text-lg">Transaction Details</CardTitle>
        </CardHeader>
        <CardContent className="space-y-4">
          <div className="grid grid-cols-2 gap-4">
            <div>
              <p className="text-sm text-muted-foreground mb-1">From</p>
              <p className="font-mono text-sm truncate" title={from}>
                {from}
              </p>
            </div>
            <div>
              <p className="text-sm text-muted-foreground mb-1">To</p>
              <p className="font-mono text-sm truncate" title={to}>
                {to}
              </p>
            </div>
          </div>

          <div className="pt-4 border-t">
            <p className="text-sm text-muted-foreground mb-1">Value</p>
            <p className="text-2xl font-bold">
              {(Number(value) / 1e18).toFixed(4)} PAS
            </p>
          </div>

          <div>
            <p className="text-sm text-muted-foreground mb-1">Timestamp</p>
            <p className="text-sm">
              {new Date(Number(timestamp) * 1000).toLocaleString()}
            </p>
          </div>

          <div>
            <p className="text-sm text-muted-foreground mb-1">Block Number</p>
            <p className="text-sm font-mono">
              {blockNumber?.toString()}
            </p>
          </div>
        </CardContent>
      </Card>
    </motion.div>
  );
}
