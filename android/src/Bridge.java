package vn.simlink.agent;

import java.io.*;
import java.net.*;
import java.nio.charset.StandardCharsets;
import java.util.concurrent.*;
import java.util.concurrent.atomic.AtomicBoolean;

/** Started by the owner's authorized PC. Only the Android app knows the local MAC key. */
public final class Bridge {
    private static final AtomicBoolean changing=new AtomicBoolean();
    private static volatile boolean running=true;
    private static volatile long lastRadio;
    private static final String STATUS =
        "echo brand=$(getprop ro.product.brand); echo model=$(getprop ro.product.model); "+
        "echo android=$(getprop ro.build.version.release); echo os=$(getprop ro.build.version.opporom); "+
        "echo ops=$(getprop gsm.operator.alpha); echo radio=$(getprop gsm.network.type); "+
        "echo data=$(settings get global mobile_data); echo air=$(settings get global airplane_mode_on); "+
        "echo wifi=$(settings get global wifi_on); echo usb=$(getprop sys.usb.config); "+
        "dumpsys battery | grep -E 'level:|temperature:'; "+
        "dumpsys connectivity | grep -E 'Current upstream|TetheredState' | head -n 8; "+
        "ip -o -4 addr show | grep -E 'rndis|usb[0-9]|ncm' || true";
    // Call only with fixed local command fragments or a parsed, bounded number of seconds.
    private static String execute(String cmd,int seconds)throws Exception{
        Process p=new ProcessBuilder("/system/bin/sh","-c",cmd).redirectErrorStream(true).start();
        try{
            if(!p.waitFor(seconds,TimeUnit.SECONDS))throw new IOException("Timeout");
            ByteArrayOutputStream buf=new ByteArrayOutputStream();
            try(InputStream in=p.getInputStream()){
                byte[] part=new byte[1024]; int count;
                while((count=in.read(part))!=-1 && buf.size()<16000)buf.write(part,0,count);
            }
            String out=buf.toString("UTF-8").trim();
            if(p.exitValue()!=0||out.contains("SecurityException")||out.contains("Permission Denial"))throw new IOException("Denied");
            return out;
        }finally{if(p.isAlive())p.destroyForcibly();}
    }
    private static boolean idle()throws Exception {
        String calls=execute("dumpsys telephony.registry | grep mCallState",5);
        if(calls.isEmpty())return false;
        for(String line:calls.split("\n")) if(!line.trim().equals("mCallState=0"))return false;
        return true;
    }
    static String handle(String op)throws Exception{
        if(op.equals("PING"))return "OK";
        if(op.equals("STATUS"))return execute(STATUS,9);
        if(op.equals("CALL"))return idle()?"IDLE":"CALL";
        if(op.equals("USBSTATE"))return execute("getprop sys.usb.state; dumpsys usb | grep -m 1 -E '^ +connected=' || true",4);
        if(!changing.compareAndSet(false,true))return "ERR BUSY";
        try{
            if(op.equals("STOP")){running=false;return "OK";}
            if(op.equals("USB")){
                execute("svc usb setFunctions rndis",6);return "OK";
            }
            if(op.equals("CELL")){
                execute("cmd connectivity airplane-mode disable && svc data enable && svc wifi disable",7);return "OK";
            }
            if(op.equals("REBOOT")){
                if(!idle())return "ERR CALL";
                // Only reachable from the local, confirmed Android button.
                new Thread(()->{
                    try{ Thread.sleep(900);execute("/system/bin/reboot",6); }catch(Exception ignored){}
                }).start();
                return "OK";
            }
            if(!op.matches("(AIR|DATA)-[0-9]{1,2}"))return "ERR COMMAND";
            int secs=Integer.parseInt(op.substring(op.indexOf('-')+1));
            if(secs<2||secs>30)return "ERR DURATION";
            if(!idle())return "ERR CALL";
            if(System.nanoTime()-lastRadio<2000000000L && lastRadio!=0)return "ERR BUSY";
            if(!execute("settings get global airplane_mode_on; settings get global mobile_data; settings get global wifi_on",6).equals("0\n1\n0"))return "ERR NETWORK";
            boolean air=op.startsWith("AIR");
            String off=air?"cmd connectivity airplane-mode enable":"svc data disable";
            String on=air?"cmd connectivity airplane-mode disable":"svc data enable";
            boolean done=false;
            try{
                execute("trap '"+on+"' EXIT HUP INT TERM; "+off+" || exit 1; sleep "+secs+"; "+on+" && trap - EXIT HUP INT TERM",secs+12);
                done=true;
            }finally{
                lastRadio=System.nanoTime();
                if(!done)execute(on,6);
            }
            return "OK";
        }finally{changing.set(false);}
    }
    public static void main(String[] args)throws Exception {
        if(android.os.Process.myUid()!=2000)throw new SecurityException("Expected Android shell");
        String key=execute("content read --uri content://vn.simlink.agent.keys/local",8);
        if(!key.matches("[0-9a-f]{64}"))throw new IOException("Local activation unavailable");
        if(args.length==1 && args[0].equals("ping")){
            System.out.println(Wire.local(key,"PING"));return;
        }
        if(args.length==1 && args[0].equals("stop")){
            try{System.out.println(Wire.local(key,"STOP"));}catch(Exception e){System.out.println("idle");}
            return;
        }
        ServerSocket server=new ServerSocket();
        server.setReuseAddress(true);
        server.bind(new InetSocketAddress("127.0.0.1",Wire.LOCAL),8);
        server.setSoTimeout(2000);
        ThreadPoolExecutor pool=new ThreadPoolExecutor(0,4,20,TimeUnit.SECONDS,new SynchronousQueue<>());
        File apk=new File(System.getenv("CLASSPATH"));
        try{
            while(running && apk.exists()){
                try{
                    Socket s=server.accept();
                    try{
                        pool.execute(()->{try(Socket conn=s){Wire.serve(conn,key,Bridge::handle);}catch(Exception ignored){}});
                    }catch(RejectedExecutionException e){s.close();}
                }catch(SocketTimeoutException ignored){}
            }
        }finally{server.close();pool.shutdown();}
    }
}
