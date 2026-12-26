/** Independently check that public byte counts agree with the transported text. */
export function validateCounts(envelope: {payload: string, stats: {
    output_bytes: number, est_tokens_in: number, est_tokens_out: number, savings_pct: number
}}): void {
    const {stats, payload} = envelope
    const size = new TextEncoder().encode(payload).length
    if (stats.output_bytes !== size || stats.est_tokens_out !== Math.ceil(size/4)) {
        throw new RangeError('Invalid byte or token count')
    }
    const saved = stats.est_tokens_in - stats.est_tokens_out
    const percent = stats.est_tokens_in ? Math.trunc(100 * saved / stats.est_tokens_in) : 0
    if (percent !== stats.savings_pct) {
        throw new RangeError('Inconsistent percentage')
    }
}
