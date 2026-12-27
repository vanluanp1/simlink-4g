package vn.simlink.agent;

import java.io.*;
import java.net.*;
import java.nio.charset.StandardCharsets;
import java.security.*;
import javax.crypto.Mac;
import javax.crypto.spec.SecretKeySpec;

/** One authenticated request per connection. No Java serialization or command strings. */
public final class Wire {
    static final int LOCAL=39661, USB=39662;
    static final SecureRandom RNG=new SecureRandom();
    static final char[] HEX="0123456789abcdef".toCharArray();
    static String hex(byte[] data) {
        char[] h=new char[data.length*2];
        for(int i=0;i<data.length;i++){ h[i*2]=HEX[(data[i]&255)>>4]; h[i*2+1]=HEX[data[i]&15]; }
        return new String(h);
    }
    static byte[] unhex(String t)throws IOException {
        if (t.length()%2!=0 || !t.matches("[0-9a-f]*")) throw new IOException("Hex");
        byte[] b=new byte[t.length()/2];
        for(int i=0;i<b.length;i++)b[i]=(byte)Integer.parseInt(t.substring(2*i,2*i+2),16);
        return b;
    }
    static String nonce(){byte[] b=new byte[16];RNG.nextBytes(b);return hex(b);}
    static String mac(String key,String msg)throws Exception {
        Mac h=Mac.getInstance("HmacSHA256");
        h.init(new SecretKeySpec(unhex(key),"HmacSHA256"));
        return hex(h.doFinal(msg.getBytes(StandardCharsets.US_ASCII)));
    }
    static void verify(String key,String msg,String sig)throws Exception{
        if(!MessageDigest.isEqual(unhex(mac(key,msg)),unhex(sig)))throw new IOException("Auth");
    }
    static String line(Socket socket,int limit)throws IOException {
        InputStream in=new BufferedInputStream(socket.getInputStream());
        StringBuilder out=new StringBuilder();
        while(out.length()<limit) {
            int ch=in.read(); if(ch==10)return out.toString();
            if(ch<32||ch>126)throw new IOException("Frame");out.append((char)ch);
        }
        throw new IOException("Length");
    }
    static void write(Socket s,String message)throws IOException {
        s.getOutputStream().write((message+"\n").getBytes(StandardCharsets.US_ASCII));
    }
    public interface Handler{String handle(String op)throws Exception;}
    public static boolean allowed(String op){return op.matches("STATUS|CALL|CELL|(AIR|DATA)-[0-9]{1,2}");}
    public static void serve(Socket s,String key,Handler handler)throws Exception{
        s.setSoTimeout(3000);
        String challenge=nonce();
        write(s,"SL1 "+challenge);
        String[] req=line(s,200).split(" ");
        if(req.length!=3 || !req[0].matches("[0-9a-f]{32}") || !req[1].matches("[A-Z0-9_-]{1,24}")) throw new IOException("Request");
        String context=challenge+":"+req[0]+":"+req[1];
        verify(key,"Q:"+context,req[2]);
        String result;
        try{result=handler.handle(req[1]);}catch(Exception e){result="ERR ACTION";}
        String body=hex(result.getBytes(StandardCharsets.UTF_8));
        write(s,body+" "+mac(key,"R:"+context+":"+body));
    }
    static String local(String key,String op)throws Exception {
        try(Socket s=new Socket()) {
            s.connect(new InetSocketAddress("127.0.0.1",LOCAL),1400);
            s.setSoTimeout(55000);
            String greet=line(s,64);
            if(!greet.matches("SL1 [0-9a-f]{32}")) throw new IOException("Hello");
            String cn=nonce(),context=greet.substring(4)+":"+cn+":"+op;
            write(s,cn+" "+op+" "+mac(key,"Q:"+context));
            String[] res=line(s,65536).split(" ");
            if(res.length!=2)throw new IOException("Response");
            verify(key,"R:"+context+":"+res[0],res[1]);
            return new String(unhex(res[0]),StandardCharsets.UTF_8);
        }
    }
}
