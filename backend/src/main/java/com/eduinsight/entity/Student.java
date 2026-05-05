package com.eduinsight.entity;

import com.baomidou.mybatisplus.annotation.IdType;
import com.baomidou.mybatisplus.annotation.TableId;
import com.baomidou.mybatisplus.annotation.TableName;
import lombok.Data;

import java.time.LocalDateTime;

@Data
@TableName("student")
public class Student {
    @TableId(type = IdType.AUTO)
    private Long id;
    private String name;
    private String studentNo;
    private String grade;
    private String className;
    private String gender;
    private String remark;
    private LocalDateTime createdAt;
    private LocalDateTime updatedAt;
}
