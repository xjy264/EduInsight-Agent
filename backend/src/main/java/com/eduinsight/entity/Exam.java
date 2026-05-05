package com.eduinsight.entity;

import com.baomidou.mybatisplus.annotation.IdType;
import com.baomidou.mybatisplus.annotation.TableId;
import com.baomidou.mybatisplus.annotation.TableName;
import lombok.Data;

import java.time.LocalDate;
import java.time.LocalDateTime;

@Data
@TableName("exam")
public class Exam {
    @TableId(type = IdType.AUTO)
    private Long id;
    private String examName;
    private String subject;
    private String grade;
    private String className;
    private LocalDate examDate;
    private String description;
    private LocalDateTime createdAt;
    private LocalDateTime updatedAt;
}
