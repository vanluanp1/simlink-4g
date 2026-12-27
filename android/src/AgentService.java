package vn.simlink.agent;

import android.app.*;
import android.content.*;
import android.os.*;
import java.io.*;
import java.net.*;
import java.util.*;
import java.util.concurrent.*;

public final class AgentService extends Service {
    static final String CHANNEL="usb";
    static volatile String status="Chưa khởi động", event="Chờ kết nối từ máy tính", gateway="";
    static volatile boolean active=false, linked=false;
    private volatile boolean run;
    private volatile ServerSocket server;
    private volatile String pcKey,localKey;
    private final ExecutorService worker=Executors.newSingleThreadExecutor();
    private final ExecutorService jobs=new ThreadPoolExecutor(0,4,30,TimeUnit.SECONDS,new SynchronousQueue<>());
    private long lastUsb;
    private String notice="";
    private void notifyState(String text){
        status=text;
        if(notice.equals(text))return;
        notice=text;
        PendingIntent tap=PendingIntent.getActivity(this,0,new Intent(this,MainActivity.class),PendingIntent.FLAG_IMMUTABLE|PendingIntent.FLAG_UPDATE_CURRENT);
        Notification n=new Notification.Builder(this,CHANNEL).setContentTitle("SimLink Agent").setContentText(text)
            .setSmallIcon(R.drawable.signal).setContentIntent(tap).setOngoing(true).build();
        startForeground(42,n);
    }
    @Override public void onCreate(){
        super.onCreate();
        getSystemService(NotificationManager.class).createNotificationChannel(new NotificationChannel(CHANNEL,"Modem USB",NotificationManager.IMPORTANCE_LOW));
        notifyState("Đang kiểm tra kết nối");
        run=true;active=true;worker.execute(this::watch);
    }
    @Override public int onStartCommand(Intent i,int f,int id){return START_STICKY;}
    @Override public IBinder onBind(Intent intent){return null;}
    @Override public void onDestroy(){
        run=false;active=false;linked=false;gateway="";
        closeListener();worker.shutdownNow();jobs.shutdown();stopForeground(true);status="Đã dừng";super.onDestroy();
    }
    private void closeListener(){
        ServerSocket ss=server;server=null;
        if(ss!=null)try{ss.close();}catch(IOException ignored){}
        gateway="";
    }
    static InterfaceAddress usb()throws Exception{
        Enumeration<NetworkInterface> all=NetworkInterface.getNetworkInterfaces();
        while(all!=null && all.hasMoreElements()){
            NetworkInterface ni=all.nextElement();
            if(!ni.getName().matches("(rndis|usb|ncm)[0-9]+") || !ni.isUp())continue;
            for(InterfaceAddress a:ni.getInterfaceAddresses())
                if(a.getAddress() instanceof Inet4Address && a.getAddress().isSiteLocalAddress() && a.getNetworkPrefixLength()>=16)return a;
        }
        return null;
    }
    static boolean peer(InterfaceAddress usb,Socket s){
        if(!s.getLocalAddress().equals(usb.getAddress()) || s.getInetAddress().equals(usb.getAddress()))return false;
        byte[] a=usb.getAddress().getAddress(),b=s.getInetAddress().getAddress();
        if(b.length!=4)return false;
        for(int i=0;i<usb.getNetworkPrefixLength();i++)if(((a[i/8]^b[i/8])&(128>>(i%8)))!=0)return false;
        return true;
    }
    private String remote(String op)throws Exception{
        // Explicit allowlist. REBOOT, USB, STOP and local configuration are NEVER remote.
        if(!Wire.allowed(op))return "ERR COMMAND";
        String key=Keys.key(this,"pc");
        if(!key.equals(pcKey))return "ERR REVOKED";
        if(op.equals("STATUS"))event="Máy tính đã xác thực  ·  "+android.text.format.DateFormat.format("HH:mm:ss",System.currentTimeMillis());
        if(op.startsWith("AIR-")||op.startsWith("DATA-"))event="Đang kết nối lại mạng di động";
        return Wire.local(localKey,op);
    }
    private void listen(InterfaceAddress info)throws IOException {
        ServerSocket ss=new ServerSocket();
        try {
            ss.setReuseAddress(true);
            ss.bind(new InetSocketAddress(info.getAddress(),Wire.USB),6);
        }catch(IOException e){ss.close();throw e;}
        gateway=info.getAddress().getHostAddress();
        server=ss;
        new Thread(()->{
            try{
                while(run && server==ss){
                    Socket s=ss.accept();
                    if(!peer(info,s)){s.close();continue;}
                    try{
                        jobs.execute(()->{
                            try(Socket conn=s){Wire.serve(conn,pcKey,this::remote);}catch(Exception ignored){}
                        });
                    }catch(RejectedExecutionException e){s.close();}
                }
            }catch(IOException ignored){}
            finally{try{ss.close();}catch(IOException ignored){}}
        },"SimLink USB").start();
    }
    private void watch(){
        int ticks=0;
        while(run){
            try{
                if(pcKey==null)pcKey=Keys.key(this,"pc");
                if(localKey==null)localKey=Keys.key(this,"local");
                if(ticks++%4==0 || !linked)linked="OK".equals(Wire.local(localKey,"PING"));
                InterfaceAddress info=usb();
                if(info==null || !linked || !info.getAddress().getHostAddress().equals(gateway) || (server!=null && server.isClosed()))closeListener();
                if(!linked){notifyState("Cần kích hoạt từ PC tin cậy");}
                else if(info==null){
                    notifyState("Đang chờ cáp USB");
                    long now=SystemClock.elapsedRealtime();
                    if(now-lastUsb>15000){
                        String usb=Wire.local(localKey,"USBSTATE");
                        if(usb.contains("connected=true") && !usb.contains("rndis") && !usb.contains("ncm")){
                            lastUsb=now;Wire.local(localKey,"USB");event="Đã yêu cầu chia sẻ mạng USB";
                        }
                    }
                }else{
                    if(server==null)listen(info);
                    notifyState("Sẵn sàng qua USB");
                }
            }catch(Exception e){
                closeListener();linked=false;notifyState("Cần kiểm tra kích hoạt hoặc USB");
            }
            try{Thread.sleep(2500);}catch(InterruptedException e){break;}
        }
        closeListener();
    }
}
