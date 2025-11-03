import { useReadContract, useWriteContract, useWaitForTransactionReceipt } from 'wagmi';
import { parseEther } from 'viem';
import contractAbi from './qrchive_abi.json';

const CONTRACT_ADDRESS = (process.env.NEXT_PUBLIC_CONTRACT_ADDRESS || '0x0000000000000000000000000000000000000000') as `0x${string}`;

export const RECEIPT_ABI = contractAbi;

export function useReceiptCount() {
  return useReadContract({
    address: CONTRACT_ADDRESS,
    abi: RECEIPT_ABI,
    functionName: 'getReceiptCount',
  });
}

export function useReceipt(receiptId: bigint | undefined) {
  const result = useReadContract({
    address: CONTRACT_ADDRESS,
    abi: RECEIPT_ABI,
    functionName: 'getReceipt',
    args: receiptId !== undefined ? [receiptId] : undefined,
    query: {
      enabled: receiptId !== undefined,
    },
  });

  // Log any errors
  if (result.error) {
    console.error('getReceipt error for ID', receiptId?.toString(), result.error);
  }

  return result;
}

export function useReceiptData(receiptId: bigint | undefined) {
  return useReadContract({
    address: CONTRACT_ADDRESS,
    abi: RECEIPT_ABI,
    functionName: 'getReceiptData',
    args: receiptId !== undefined ? [receiptId] : undefined,
    query: {
      enabled: receiptId !== undefined,
    },
  });
}

export function useSendWithReceipt() {
  const { writeContract, data: hash, isPending, error } = useWriteContract();

  const { isLoading: isConfirming, isSuccess: isConfirmed } = useWaitForTransactionReceipt({
    hash,
  });

  const sendWithReceipt = (recipient: `0x${string}`, style: number, value: string) => {
    writeContract({
      address: CONTRACT_ADDRESS,
      abi: RECEIPT_ABI,
      functionName: 'sendWithReceipt',
      args: [recipient, style],
      value: parseEther(value),
    });
  };

  return {
    sendWithReceipt,
    hash,
    isPending,
    isConfirming,
    isConfirmed,
    error,
  };
}

export { CONTRACT_ADDRESS };
