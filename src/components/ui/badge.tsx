import * as React from "react";
import { cva, type VariantProps } from "class-variance-authority";
import { cn } from "@/lib/utils";

const badgeVariants = cva(
  "inline-flex items-center gap-1 rounded-full px-2.5 py-0.5 text-xs font-medium",
  {
    variants: {
      variant: {
        default: "bg-slate-800 text-slate-200",
        success: "bg-emerald-500/15 text-emerald-300 ring-1 ring-emerald-500/30",
        warning: "bg-amber-500/15 text-amber-300 ring-1 ring-amber-500/30",
        danger: "bg-rose-500/15 text-rose-300 ring-1 ring-rose-500/30",
        info: "bg-brand-500/15 text-brand-100 ring-1 ring-brand-500/30",
      },
    },
    defaultVariants: { variant: "default" },
  }
);

export interface BadgeProps
  extends React.HTMLAttributes<HTMLSpanElement>,
    VariantProps<typeof badgeVariants> {}

export function Badge({ className, variant, ...props }: BadgeProps) {
  return (
    <span className={cn(badgeVariants({ variant }), className)} {...props} />
  );
}
