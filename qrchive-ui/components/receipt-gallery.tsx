'use client';

import { useState } from 'react';
import { useReceiptCount, useReceipt } from '@/lib/contract';
import { Card } from '@/components/ui/card';
import { Badge } from '@/components/ui/badge';
import { Loader2 } from 'lucide-react';
import { motion } from 'framer-motion';

const STYLE_NAMES = ['Geometric', 'Minimal', 'Organic', 'Cyberpunk'];

function ReceiptCard({ receiptId, onClick }: { receiptId: bigint; onClick: () => void }) {
  const { data: svg, isLoading } = useReceipt(receiptId);

  return (
    <motion.div
      initial={{ opacity: 0, scale: 0.95 }}
      animate={{ opacity: 1, scale: 1 }}
      whileHover={{ scale: 1.02, y: -4 }}
      transition={{ duration: 0.2 }}
    >
      <Card
        className="cursor-pointer overflow-hidden group hover:shadow-lg transition-all"
        onClick={onClick}
      >
        {isLoading ? (
          <div className="aspect-[3/2] flex items-center justify-center bg-muted">
            <Loader2 className="w-6 h-6 animate-spin text-muted-foreground" />
          </div>
        ) : svg ? (
          <div
            className="aspect-[3/2] bg-gradient-to-br from-background to-muted/30"
            dangerouslySetInnerHTML={{ __html: svg as string }}
          />
        ) : (
          <div className="aspect-[3/2] flex items-center justify-center bg-muted">
            <p className="text-sm text-muted-foreground">No preview</p>
          </div>
        )}
        <div className="p-3 border-t">
          <p className="font-mono text-sm font-semibold">Receipt #{receiptId.toString()}</p>
        </div>
      </Card>
    </motion.div>
  );
}

interface ReceiptGalleryProps {
  onSelectReceipt?: (receiptId: bigint) => void;
  limit?: number;
}

export function ReceiptGallery({ onSelectReceipt, limit = 8 }: ReceiptGalleryProps) {
  const { data: count, isLoading } = useReceiptCount();

  if (isLoading) {
    return (
      <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
        {[...Array(4)].map((_, i) => (
          <Card key={i} className="overflow-hidden">
            <div className="aspect-[3/2] bg-muted animate-pulse" />
            <div className="p-3 border-t">
              <div className="h-5 bg-muted rounded animate-pulse" />
            </div>
          </Card>
        ))}
      </div>
    );
  }

  if (!count || count === 0n) {
    return (
      <div className="text-center py-12">
        <p className="text-muted-foreground">No receipts yet</p>
        <p className="text-sm text-muted-foreground mt-2">
          Send your first verified transfer to generate a receipt
        </p>
      </div>
    );
  }

  const totalReceipts = Number(count);
  const displayCount = Math.min(totalReceipts, limit);
  const receipts = Array.from({ length: displayCount }, (_, i) => BigInt(totalReceipts - 1 - i));

  return (
    <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
      {receipts.map((id) => (
        <ReceiptCard
          key={id.toString()}
          receiptId={id}
          onClick={() => onSelectReceipt?.(id)}
        />
      ))}
    </div>
  );
}
