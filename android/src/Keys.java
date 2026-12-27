package vn.simlink.agent;

import android.content.*;
import android.database.Cursor;
import android.net.Uri;
import android.os.*;
import java.io.*;
import java.nio.charset.StandardCharsets;
import java.security.SecureRandom;

/** Provisioning is accessible only from an already-authorized Android shell. */
public final class Keys extends ContentProvider {
    public static synchronized String key(Context ctx, String name) throws IOException {
        if (!name.equals("pc") && !name.equals("local")) throw new IOException("key");
        File file = new File(ctx.getFilesDir(), name);
        if (!file.isFile()) {
            byte[] bytes = new byte[32];
            new SecureRandom().nextBytes(bytes);
            try (FileOutputStream out = ctx.openFileOutput(name,Context.MODE_PRIVATE)) {
                out.write(Wire.hex(bytes).getBytes(StandardCharsets.US_ASCII));
            }
        }
        try (BufferedReader in = new BufferedReader(new FileReader(file))) {
            String s=in.readLine();
            if (s==null || !s.matches("[0-9a-f]{64}")) throw new IOException("key");
            return s;
        }
    }
    @Override public ParcelFileDescriptor openFile(Uri uri, String mode) throws FileNotFoundException {
        if (Binder.getCallingUid()!=2000 || !"r".equals(mode)) throw new SecurityException("Shell only");
        String name=uri.getLastPathSegment();
        try {
            key(getContext(),name);
            return ParcelFileDescriptor.open(new File(getContext().getFilesDir(),name),ParcelFileDescriptor.MODE_READ_ONLY);
        } catch (IOException e) { throw new FileNotFoundException("No key"); }
    }
    @Override public boolean onCreate(){return true;}
    @Override public String getType(Uri uri){return "application/octet-stream";}
    @Override public Cursor query(Uri uri,String[] a,String b,String[] c,String d){return null;}
    @Override public Uri insert(Uri uri,ContentValues v){throw new UnsupportedOperationException();}
    @Override public int delete(Uri uri,String s,String[] a){throw new UnsupportedOperationException();}
    @Override public int update(Uri uri,ContentValues v,String s,String[] a){throw new UnsupportedOperationException();}
}
