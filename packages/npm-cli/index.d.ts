export interface Envelope {
 readonly session:string
 ctp_version:"1.0"
 mode:"shield"|"pack"|"pack+shield"|"passthrough"
 payload:string
 pointers?:{id:string,digest:string,start:number,end:number}[]
 receipt:Record<string,string|number>
 stats:{input_bytes:number,output_bytes:number,est_tokens_in:number,est_tokens_out:number,masked_count:number,savings_pct:number,latency_us:number,content_type:string}
}
export function binary():string
export function pack(s:string,policy?:string):Envelope
export function shield(s:string,policy?:string):Envelope
export function pipe(s:string,policy?:string):Envelope
export function unpack(e:Envelope):string
export function unshield(s:string,e:Envelope):string
export function verifyReceipt(receipt:Envelope["receipt"], publicKeyPath:string):boolean
