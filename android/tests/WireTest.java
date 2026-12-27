import java.net.*;
import java.io.*;
import vn.simlink.agent.Wire;
class WireTest {
    public static void main(String[] args)throws Exception{
        try(ServerSocket server=new ServerSocket(0,4,InetAddress.getByName("127.0.0.1"))){
            server.setSoTimeout(10000);
            System.out.println(server.getLocalPort());
            int[] count={0};
            for(int i=0;i<3;i++){
                try(Socket s=server.accept()){
                    Wire.serve(s,"35".repeat(32),cmd->{
                        if(!Wire.allowed(cmd))return "ERR COMMAND";
                        count[0]++;
                        return "OK";
                    });
                }catch(IOException expected){if(i!=1)throw expected;}
            }
            if(count[0]!=1 || Wire.allowed("USB") || Wire.allowed("STOP") || Wire.allowed("REBOOT"))throw new AssertionError("Unexpected permission");
        }
    }
}
