# Switchboard

Prototype giao diện cho workspace làm việc với nhiều project local và nhiều AI provider.

## Chạy local

```sh
npm install
npm run dev
```

## Hiện có

- Chuyển qua lại giữa nhiều project và lưu danh sách trên trình duyệt.
- Thêm project bằng đường dẫn thư mục local.
- Thêm provider profile bằng đường dẫn thư mục config, đổi provider ngay, sắp thứ tự fallback và bật/tắt profile.
- Lưu cài đặt prototype trong `localStorage`.

Phần gửi prompt hiện chưa kết nối API hoặc CLI. Đường dẫn project/provider đang là dữ liệu giao diện; bước tiếp theo là thêm local backend và adapter cho từng CLI/API để đọc config an toàn, chạy hội thoại theo project và tự fallback khi provider lỗi hoặc hết usage.
