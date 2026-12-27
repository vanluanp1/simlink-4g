package vn.simlink.agent;

import android.app.*;
import android.content.*;
import android.graphics.*;
import android.graphics.drawable.GradientDrawable;
import android.os.*;
import android.view.*;
import android.widget.*;

public final class MainActivity extends Activity {
    private static final int BG=0xff0c121c, INK=0xffedf4fb, MUTED=0xffa6bbcf, MINT=0xff4ae0bd, PANEL=0xff152130, AMBER=0xffffbf75;
    private final Handler timer=new Handler(Looper.getMainLooper());
    private TextView state,info,sub,last;
    private Button usb,air,boot,stop;
    private boolean busy;
    private int dp(int n){return Math.round(n*getResources().getDisplayMetrics().density);}
    private GradientDrawable bg(int c,int radius){GradientDrawable g=new GradientDrawable();g.setColor(c);g.setCornerRadius(dp(radius));return g;}
    private LinearLayout box(LinearLayout parent,int color,int pad){
        LinearLayout b=new LinearLayout(this);b.setOrientation(LinearLayout.VERTICAL);
        b.setPadding(dp(pad),dp(pad),dp(pad),dp(pad));b.setBackground(bg(color,18));
        if(parent!=null)add(parent,b,14);return b;
    }
    private void add(LinearLayout p,View v,int margin){
        LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(-1,-2);lp.topMargin=dp(margin);p.addView(v,lp);
    }
    private TextView label(LinearLayout p,String title,int size,int color,boolean bold,int margin){
        TextView t=new TextView(this);t.setText(title);t.setTextSize(size);t.setTextColor(color);
        t.setTypeface(Typeface.create("sans-serif",bold?Typeface.BOLD:Typeface.NORMAL));t.setLineSpacing(dp(2),1);
        add(p,t,margin);return t;
    }
    private Button button(LinearLayout p,String title,int color,int ink,View.OnClickListener listener){
        Button b=new Button(this);b.setText(title);b.setAllCaps(false);b.setTextSize(16);b.setTextColor(ink);b.setTypeface(Typeface.DEFAULT_BOLD);
        b.setBackground(bg(color,13));b.setMinHeight(dp(52));b.setOnClickListener(listener);b.setFilterTouchesWhenObscured(true);add(p,b,12);return b;
    }
    private void begin(){startForegroundService(new Intent(this,AgentService.class));}
    private void confirm(String title,String msg,String yes,Runnable action){
        new AlertDialog.Builder(this).setTitle(title).setMessage(msg).setNegativeButton("Hủy",null)
            .setPositiveButton(yes,(d,w)->action.run()).show();
    }
    private void local(String op){
        if(busy)return;
        busy=true;last.setText("Đang thực hiện…");
        new Thread(()->{
            String result;
            try{
                String reply=Wire.local(Keys.key(this,"local"),op);
                if("ERR CALL".equals(reply))result="Có cuộc gọi hoặc không xác minh được SIM.";
                else if(!reply.equals("OK"))result="Chưa thực hiện được. Kiểm tra dữ liệu, Wi-Fi và quyền kích hoạt.";
                else if(op.equals("REBOOT"))result="Đã yêu cầu khởi động lại. Nếu máy không khởi động, dùng phím nguồn.";
                else if(op.equals("USB"))result="Đã yêu cầu bật mạng USB. Nếu chưa có mạng, mở cài đặt chia sẻ.";
                else result="Đã kết nối lại. Xem IP công khai trên SimLink PC.";
            }catch(Exception e){result="Cần kích hoạt lại Agent bằng PC đã tin cậy.";}
            final String msg=result;runOnUiThread(()->{busy=false;last.setText(msg);});
        }).start();
    }
    private final Runnable refresh=new Runnable(){
        public void run(){
            boolean ok=AgentService.active&&AgentService.linked;
            state.setText(AgentService.status);state.setTextColor(ok?MINT:AMBER);
            info.setText(Build.MANUFACTURER.toUpperCase()+"  "+Build.MODEL+"   ·   Android "+Build.VERSION.RELEASE);
            sub.setText(ok?(AgentService.gateway.isEmpty()?"Cắm cáp dữ liệu. Nếu cần, chọn Khôi phục USB.":AgentService.event):
                (AgentService.active?"Sau khi khởi động lại Android, chạy Activate-Agent trên PC đã cấp quyền.":"Bật lại để kết nối với máy tính."));
            for(Button b:new Button[]{usb,air,boot}){b.setEnabled(ok&&!busy);b.setAlpha(ok&&!busy?1f:.45f);}
            stop.setText(AgentService.active?"Tạm dừng Agent":"Bật Agent");stop.setEnabled(!busy);
            timer.postDelayed(this,1000);
        }
    };
    @Override protected void onCreate(Bundle b){
        super.onCreate(b);
        getWindow().setStatusBarColor(BG);getWindow().setNavigationBarColor(BG);
        ScrollView sc=new ScrollView(this);sc.setBackgroundColor(BG);
        LinearLayout page=box(null,BG,22);sc.addView(page);
        label(page,"SIMLINK    /    4G USB",13,MINT,true,3);
        label(page,"SimLink Agent",30,INK,true,5);
        LinearLayout card=box(page,0xff103137,18);
        state=label(card,"Đang kết nối",21,MINT,true,0);
        info=label(card,"",14,INK,true,9);sub=label(card,"",14,MUTED,false,8);
        usb=button(page,"Khôi phục chia sẻ USB",MINT,BG,v->local("USB"));
        air=button(page,"Kết nối lại 4G",PANEL,INK,v->confirm("Kết nối lại 4G?","Bật chế độ máy bay 10 giây. Cả hai SIM sẽ mất sóng tạm thời.","Tiếp tục",()->local("AIR-10")));
        boot=button(page,"Khởi động lại Android",0xff392d29,AMBER,v->confirm("Khởi động lại điện thoại?","Không xóa dữ liệu. Hãy lưu công việc trước. Sau khi khởi động lại, cần PC đã tin cậy để kích hoạt lại bộ điều khiển.","Khởi động lại",()->local("REBOOT")));
        last=label(page,"Khi PC không nhận cáp, hãy thử khôi phục USB trước khi khởi động lại.",14,MUTED,false,13);
        stop=button(page,"Tạm dừng Agent",PANEL,INK,v->{
            if(AgentService.active)stopService(new Intent(this,AgentService.class));else begin();
        });
        button(page,"Mở cài đặt mạng",PANEL,MUTED,v->startActivity(new Intent(android.provider.Settings.ACTION_WIRELESS_SETTINGS)));
        button(page,"Thu hồi quyền tất cả PC",PANEL,AMBER,v->confirm("Thu hồi khóa SimLink?","Các bản PC đã ghép sẽ ngừng hoạt động. Chạy Activate-Agent để tạo lại gói PC.","Thu hồi",()->{
            stopService(new Intent(this,AgentService.class));
            synchronized(Keys.class){deleteFile("pc");}
            last.setText("Đã thu hồi khóa kết nối máy tính.");
        }));
        label(page,"v1.1.0   ·   Điều khiển qua mạng USB đã ghép",12,MUTED,false,17);
        setContentView(sc);
        if(b==null&&!AgentService.active)begin();
    }
    @Override protected void onResume(){super.onResume();timer.post(refresh);}
    @Override protected void onPause(){timer.removeCallbacks(refresh);super.onPause();}
}
