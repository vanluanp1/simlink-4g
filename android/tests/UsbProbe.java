package vn.simlink.agent;

import java.net.*;
import java.io.*;
import java.util.concurrent.atomic.AtomicBoolean;

/** Foreground, short-lived test. Not included in the APK. No reboot or arbitrary operations. */
public final class UsbProbe {
    public static void main(String[] args)throws Exception{
        if(!"PCHM10".equals(android.os.Build.MODEL) || android.os.Process.myUid()!=2000)throw new IOException("Unexpected device");
        String key=new BufferedReader(new InputStreamReader(System.in)).readLine();
        if(key==null||!key.matches("[0-9a-f]{64}"))throw new IOException("Missing test secret");
        final long deadline=System.nanoTime()+120000000000L;
        AtomicBoolean cycled=new AtomicBoolean();
        InterfaceAddress usb=AgentService.usb();
        if(usb==null)throw new IOException("No USB interface");
        try(ServerSocket socket=new ServerSocket()){
            socket.setReuseAddress(true);
            socket.bind(new InetSocketAddress(usb.getAddress(),Wire.USB),2);
            socket.setSoTimeout(14000);
            System.out.println("USB probe ready");
            while(System.nanoTime()<deadline){
                try(Socket c=socket.accept()){
                    if(!AgentService.peer(usb,c))continue;
                    Wire.serve(c,key,op->{
                        if(!op.equals("STATUS")&&!op.equals("CALL")&&!(op.equals("AIR-10")&&cycled.compareAndSet(false,true)))return "ERR COMMAND";
                        String answer=Bridge.handle(op);
                        System.out.println("Checked "+op+" "+(!answer.startsWith("ERR")));
                        return answer;
                    });
                }catch(SocketTimeoutException e){if(cycled.get())break;}
                catch(IOException e){System.out.println("Dropped invalid request");}
            }
        }
    }
}
